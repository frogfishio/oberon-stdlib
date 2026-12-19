# Process · acceptance cases

17 December 2026 · [API](PROCESS.md)

Launch the built executable directly, without a shell. Supply argv and
a minimal child environment explicitly. Capture stdout, stderr and return
status separately. Use a timeout. Seed every STRING output with "keep".
On failure require unchanged output and no implicit diagnostics.

| ID | Probe | Required result |
|---|---|---|
| PR01 | Invocation name alone, then a synthetic zero-slot host | ArgumentCount is zero in both. ProgramName succeeds for the first and returns Missing for the second. |
| PR02 | Custom invocation spelling, empty first operand, café 🙂, -- and -x | Count 4. Exact user values at 0 through 3. ProgramName preserves the alias. |
| PR03 | Request -1, count and maximum INTEGER | InvalidIndex before host access or index addition. A subsequent valid lookup succeeds. |
| PR04 | Empty invocation spelling or unavailable name with one operand | Ok with empty name or Missing respectively. The operand remains accessible at zero. |
| PR05 | Retain one argument and environment value across other calls | Earlier values remain intact, including after overwriting the output variables. |
| PR06 | Absent variable, present empty value, value with equals signs and LF | Missing preserves output. Both present values succeed exactly. |
| PR07 | Empty name, embedded NUL, embedded equals sign | InvalidName before any host lookup. No truncated lookup of a valid prefix. |
| PR08 | Distinctly cased variables and Unicode names | Observe host lookup rules. No library case folding or normalization. |
| PR09 | Unrepresentable selected argument or environment value on a byte-oriented host | Unrepresentable, no trap or replacement text. Count and unrelated valid lookups still work. |
| PR10 | Denied or unavailable environment facility | Failed or Unsupported. Neither is Missing. Do not choose a default or expose a secret. |
| PR11 | Return 0, 1, 2, 42 or 64 normally from Main.main | Parent observes each status and a success marker. Distinguish traps using markers and runtime diagnostics. |
| PR12 | Greeting with no operand, empty operand, empty environment value, Unicode and excess arguments | Exact fixture outputs. An empty operand wins over the environment. Usage goes only to stderr. |
| PR13 | Redirect greeting output to a full device and separately fail the usage diagnostic | Output failure returns 1 with a diagnostic on functioning stderr. Usage remains 64 even when stderr fails. |
| PR14 | Environment forced to fail with one operand, then with two | No environment lookup in either case. One operand prints normally. Two return usage. |

## Replay

Run `bosun console` at the repository root for the
[combined native checks](IO-CONSOLE-TESTS.md#evidence). PR01–PR10 use a
scripted argument vector and environment. Error cases deliberately write
a temporary value to verify the wrapper protects the caller. PR11 runs
five separate native exits with a completion marker. PR12–PR14 invoke
the greeting body as a test procedure with scripted streams and lookup
counters. The harness renames only its entry and checks the primary status
even when stderr fails.

The same task exercises the provided profile with the unmodified
greeting, real arguments, binary pipes and environment variables.
PR09 supplies byte FF in both an argument and INVALID_UTF8. The client checks
Unrepresentable, the prior value, the argument count and unrelated valid lookups.

```sh
bosun console std=$CAPTAIN/std debug=$OBERON_DEBUG release=$OBERON_RELEASE gritpack=$GRITPACK scratch=$TMPDIR
```

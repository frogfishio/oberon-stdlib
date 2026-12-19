# Process.Children · launch, wait, cancel and reap

RC4 working candidate · [Acceptance cases](PROCESS-CHILDREN-TESTS.md)

The compiler provides Host.Children. A private registry owns one host handle
per live child. The wrapper stores only a non-recycled identity in the public
record. Reservation failure returns Exhausted before Spawn.

## Scope

Start one program with an explicit argument vector, wait for it with a
bounded timeout, cancel it and collect its outcome exactly once. Nothing
else. Pools, admission limits, job pipes, framing, retries and scheduling
stay in oberon-workers. Shell syntax,
PATH lookup, quoting, glob expansion, working-directory changes, process
groups, pseudo-terminals and capturing output need separate designs.

## Client

```oberon
IMPORT P := Process.Children, Time;
VAR child: P.Child; outcome: P.Outcome; args: ARRAY 2 OF STRING;
    status, sent: INTEGER;
BEGIN
  args[0] := "--check"; args[1] := "café 🙂.txt";
  status := P.Start(child, "/usr/bin/tool", args, 2);
  IF status = P.Ok THEN
    status := P.Wait(child, 5000, outcome);
    IF status = P.Pending THEN
      sent := P.Kill(child);                    (* cancel *)
      REPEAT status := P.Wait(child, Time.MaxWaitMillis, outcome)
      UNTIL status # P.Pending                  (* reap *)
    END;
    IF (status = P.Ok) & P.Succeeded(outcome) THEN Use END
  END
```

Every successful Start obliges the owner to call Wait until it returns Ok,
including after Kill or Terminate. Only that call releases the OS child.

## Interface

A separate module, so programs that only read arguments or the environment
never depend on the execution binding and still link on platforms without it.

```oberon
MODULE Process.Children;
CONST
  Ok* = 0; Missing* = 1; Pending* = 2; Invalid* = 3; Busy* = 4;
  Inactive* = 5; Failed* = 6; Denied* = 7; Unexecutable* = 8;
  TooLarge* = 9; Exhausted* = 10; Unsupported* = 11;
  None* = 0; Exited* = 1; Signalled* = 2; Unknown* = 3;   (* outcome kinds *)
  Inherit* = 0; Discard* = 1;                           (* stream dispositions *)
TYPE
  Child* = RECORD (* private: identity *) END;
  Outcome* = RECORD (* private: kind and code *) END;
  Setup* = RECORD input*, output*, error*: INTEGER END;

PROCEDURE Start*(VAR child: Child; program: STRING;
                 args: ARRAY OF STRING; count: INTEGER): INTEGER;
PROCEDURE StartWith*(VAR child: Child; program: STRING;
                     args: ARRAY OF STRING; count: INTEGER;
                     env: ARRAY OF STRING; variables: INTEGER;
                     setup: Setup): INTEGER;
PROCEDURE Wait*(VAR child: Child; timeoutMillis: INTEGER;
                VAR outcome: Outcome): INTEGER;
PROCEDURE Terminate*(VAR child: Child): INTEGER;
PROCEDURE Kill*(VAR child: Child): INTEGER;
PROCEDURE Active*(VAR child: Child): BOOLEAN;
PROCEDURE Kind*(outcome: Outcome): INTEGER;
PROCEDURE Code*(outcome: Outcome): INTEGER;
PROCEDURE Succeeded*(outcome: Outcome): BOOLEAN;
```

`ARRAY OF STRING` parameters compile with the pinned compiler
(`3256bfc4…`). No exported procedure takes a shell string.

### Start and StartWith

- The child sees `program` as its argument zero, then `args[0]` through
  `args[count-1]`. `0 ≤ count ≤ LEN(args)`. Elements at or beyond `count`
  are not read. Empty strings, spaces, quotes, `--`, `$`, `*` and Unicode
  are passed through as data.
- `program` is a path. There is no PATH search. A relative path resolves
  against the current working directory, exactly as the OS does for any
  relative path. A bare `tool` therefore runs `./tool`, never a PATH entry.
- Start gives the child an **empty environment** and inherits the three
  standard streams. StartWith supplies `env[0..variables-1]` as complete
  `NAME=value` entries. Names follow [Environment](PROCESS.md#environment)
  rules: nonempty, no U+0000, no `=`. Values may contain `=` but not U+0000.
  A repeated name is Invalid. Nothing from the parent environment is copied
  implicitly. Copy a variable explicitly with Process.Environment.
- `Setup` fields select each standard stream. Inherit (zero, the default)
  shares the parent's stream. Discard connects the null device. Other values
  are Invalid. Pipes are not offered; use Workers for job pipes.
- All validation runs before any host call. Invalid, Busy and the spawn
  failures below leave `child` unchanged, create no process and need no Wait.
- An active `child` returns Busy. Start never replaces a live child.
- Results: Ok (child started and owned), Missing (no such program or path
  component), Denied (not executable, a directory or permission refused),
  Unexecutable (unknown executable format), TooLarge (arguments and
  environment exceed the OS limit), Exhausted (process, descriptor or
  memory limits; retry may succeed later), Unsupported (no process creation
  on this platform or kernel), Failed (other OS errors).
- Ok means the new program image was loaded. An exit status 127 from the
  child is always the program's own, never a failed exec.

### Wait, Terminate and Kill

- `Wait(child, timeoutMillis, outcome)` waits at most `timeoutMillis`
  (0 … Time.MaxWaitMillis, so Time.WaitMillis converts a remaining Duration).
  Zero polls. Ok means the child has ended and is now collected: `outcome`
  is written, the child becomes inactive and every copy is stale. Pending
  means the timeout elapsed with the child still running; `outcome` and
  `child` are unchanged. Inactive means there is nothing to collect (zero
  value, already collected or a stale copy). Invalid rejects a timeout
  outside the range before any host call.
- An interrupted wait resumes with the remaining time. Pending is never
  reported before the timeout has elapsed.
- Terminate asks the child to stop (SIGTERM on POSIX). Kill ends it at
  once (SIGKILL on POSIX). Both return Ok when the request was delivered,
  including to a child that already ended but is not yet collected, where
  it has no effect. Inactive means already collected. Unsupported means
  the platform has no polite stop (Terminate on Windows, by platform
  decision 3). Neither consumes the child. Always Wait afterwards. The
  outcome reports what actually happened, so a child that exited normally
  before Kill reports Exited.
- Cancellation never undoes effects the child already performed and
  reaches only the direct child. Grandchildren are outside this contract.

### Outcome

| Kind | Code | Meaning |
|---|---|---|
| None | −1 | Zero value, never written by Wait |
| Exited | 0 … 255 on POSIX, 0 … 4294967295 on Windows | Normal exit status. Linux keeps the low eight bits. |
| Signalled | signal number | Ended by a signal (POSIX only) |
| Unknown | −1 | Collected but the status is unavailable (Linux ECHILD when SIGCHLD was inherited as ignored). Treat as failure. Never infer success. |

`Succeeded(outcome)` is TRUE only for Exited with code 0.

### Ownership and lifetime

- Child is a single-owner value. A copy aliases the same host identity.
  Collecting through any copy retires the identity for all of them; the
  others then return Inactive. Host identities are never reused, so a stale
  copy can never reach a later child, even one whose OS process ID or
  descriptor number matches.
- Losing the last copy of an active Child leaks a zombie and a process
  descriptor until program exit. There is no finalizer. Program exit does
  not kill running children.
- Process.Children never collects a child it did not start, never installs
  a SIGCHLD handler and never waits for "any child", so Workers jobs in the
  same program are unaffected.
- All procedures require a hosted heap. The module is unavailable under
  `--heap none`.

## Host boundary

Use the compiler prelude directly. Spawn validates and loads the program.
Wait consumes a handle only on success. Terminate and Kill retain ownership.
Linux inherits ignored signals. No shell, C fallback or platform package.

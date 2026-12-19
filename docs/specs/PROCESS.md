# Process · invocation and environment

17 December 2026 · Implemented with scripted providers · [Acceptance cases](PROCESS-TESTS.md) · [IO.Console](IO-CONSOLE.md)

**Argument zero is the first user argument.** Iteration and indexing use
the same zero-based convention as STRING and arrays. The invocation name
has a separate query. Empty arguments count. No arguments means zero.

```oberon
IMPORT Process, IO, C := IO.Console;
```

```oberon
IF Process.ArgumentCount() = 1 THEN
  status := Process.Argument(0, path);
  IF status = Process.Ok THEN UsePath(path) END
ELSE
  diagnostic := C.ErrorLine("usage: inspect PATH")
END
```

## Public interface

```oberon
CONST Ok* = 0; Missing* = 1; InvalidIndex* = 2; InvalidName* = 3;
      Unrepresentable* = 4; Unsupported* = 5; Failed* = 6;

PROCEDURE ArgumentCount*(): INTEGER;
PROCEDURE Argument*(index: INTEGER; VAR value: STRING): INTEGER;
PROCEDURE ProgramName*(VAR value: STRING): INTEGER;
PROCEDURE Environment*(name: STRING; VAR value: STRING): INTEGER;
```

Compare the three lookup results to Process constants. ArgumentCount
returns a count directly. No mutable iterator or process-wide error slot.
Only Ok assigns value. Use a separate variable for a lookup key and its
result. A retained STRING survives later lookups without a caller buffer.

### Arguments

The argument list is fixed at entry. Enumerating its count does not
convert text. Reject negative indexes and indexes at or above the count
before requesting a value or adding a host offset. Missing is never
an out-of-range argument. Empty text, whitespace, quotes, Unicode, an
option-looking value and a literal `--` are data. Do not split, unquote,
normalize, expand globs or parse options. That policy belongs to oberon-cli.

ProgramName reads the invocation spelling when supplied, including any
directory or alias. It can be an empty STRING. Missing means no invocation
slot exists. Do not use this value to find resources, identify an executable
or authorize access. Never reconstruct it from the working directory.
On Linux the host includes the invocation slot in its count. The adapter
must cope with a host count of zero without underflow.

### Environment

```oberon
status := Process.Environment("APP_MODE", mode);
IF status = Process.Missing THEN mode := "default"
ELSIF status # Process.Ok THEN ReportLookup(status)
END
```

An existing empty value succeeds and stays empty. Only Missing selects
the fallback. Reject empty names and names containing U+0000 or `=` as
InvalidName before host access. Other names pass through unchanged. The
host determines case sensitivity. A value may contain `=`, spaces and
newlines. Never print a value or include it in a diagnostic implicitly.

Look up only the requested name. There is no enumeration, mutation or
promise that separate lookups observe one coherent environment snapshot.
A returned value remains valid even if a later lookup changes. Unrepresentable
means the selected native text cannot be converted losslessly to STRING.
Never silently substitute U+FFFD. An unrelated invalid argument or variable
must not prevent access to a valid entry. Unsupported means the host does
not provide that lookup. Other host failures return Failed.

### Exit and ownership

Return an INTEGER from Main.main. Oberon-07z §12.1 explicitly excludes an
Exit procedure. Complete application cleanup and decide the result in the
caller. Values 1 and 2 can also indicate traps. Check captured diagnostics
when testing normal exits. Use small portable application codes, for
example 0 for success, 1 for failure and 64 for usage in the sample.
These are client conventions. The Linux host projects the low eight bits.

The [reference greeting client](../../tests/console/reference/greeting.ob) shows the precedence of a
supplied argument, a present environment value and a default. It writes
results and diagnostics to different streams. Process itself performs no
I/O on those streams. Child processes are proposed separately in
[Process.Children](PROCESS-CHILDREN.md), blocked on a Host.Children binding.
Environment changes, working directory changes, signal handlers and worker
pools require separate designs.

# Runnable examples

[Installation](../README.md#install) · [Module guide](../README.md#modules)

Replace `src/main.ob` with **one** complete program below. From the application root run `oberon build . -o demo` followed by `./demo`. Each exits silently with status zero on success. Run in a disposable directory because the publication example replaces `settings.txt`. Try `-O` for optimized code. The separate [file example](../README.md#install) prints its result.

## Publish a file with explicit sync

Run in a writable Linux test directory. **This replaces `settings.txt`.**
Use [FinishDurable](IO.md#iofiles) while the writer is open. This example
returns 1 on a definite refusal, 2 when the new file is visible but directory
sync failed, and 3 when publication is uncertain. Inspect the destination
before acting on an uncertain result. Keep the report for diagnostics.

```oberon
MODULE Main;
IMPORT IO, F := IO.Files;
PROCEDURE main*(): INTEGER;
VAR ticket: F.Replacement; writer: F.File; report: F.Report;
    data: ARRAY 2 OF BYTE; sent, status, code: INTEGER;
BEGIN
  data[0] := 52; data[1] := 50;
  status := F.BeginReplace(ticket, writer, "settings.txt", report);
  IF status = IO.Ok THEN
    status := F.WriteAll(writer, data, sent);
    IF status = IO.Ok THEN status := F.FinishDurable(ticket, report)
    ELSE
      IF F.CancelReplace(ticket, report) # IO.Ok THEN status := IO.Failed END
    END
  END;
  IF status = IO.Ok THEN code := 0
  ELSIF report.publication = F.Published THEN code := 2
  ELSIF report.publication = F.Unknown THEN code := 3
  ELSE code := 1
  END
  RETURN code
END main;
END Main.
```

## Run and collect a child

On Linux, run this example with the default heap and `/bin/true` available.
A timeout leaves the caller responsible for the child. This small program
waits again until the child is collected. A service can request termination
before resuming its wait. See [child ownership](Platform.md#processchildren).

```oberon
MODULE Main;
IMPORT P := Process.Children;
PROCEDURE main*(): INTEGER;
VAR child: P.Child; result: P.Outcome; args: ARRAY 1 OF STRING;
    status: INTEGER;
BEGIN
  ASSERT(P.Start(child, "/bin/true", args, 0) = P.Ok);
  REPEAT
    status := P.Wait(child, 1000, result)
  UNTIL status # P.Pending;
  ASSERT(status = P.Ok);
  ASSERT(P.Succeeded(result));
  ASSERT(~P.Active(child))
  RETURN 0
END main;
END Main.
```

## Keep a snapshot after reusing a builder

```oberon
MODULE Main;
IMPORT B := Text.Builder;
PROCEDURE main*(): INTEGER;
VAR b: B.Builder; saved: STRING;
BEGIN
  ASSERT(B.Init(b, 19) & B.Append(b, "port=") & B.AppendInt(b, 443)
      & B.Append(b, " ready=") & B.AppendBool(b, TRUE));
  saved := B.Snapshot(b);
  B.Reset(b);
  ASSERT(saved = "port=443 ready=true")
  RETURN 0
END main;
END Main.
```

## Collect bytes

```oberon
MODULE Main;
IMPORT Out := Bytes.Builder;
PROCEDURE main*(): INTEGER;
VAR b: Out.Builder; data: BYTES;
BEGIN
  Out.PutText(b, "size="); Out.PutInt(b, 42); Out.Put(b, 10);
  ASSERT(Out.Finish(b, data));
  ASSERT(data = BYTES("size=42\n"::bytes))
  RETURN 0
END main;
END Main.
```

## Convert the maximum unsigned integer

```oberon
MODULE Main;
IMPORT Text, P := Text.Parse;
PROCEDURE main*(): INTEGER;
VAR n: UINT64; at: INTEGER;
BEGIN
  ASSERT(Text.ParseUInt("18446744073709551615", n, at) = P.Ok);
  ASSERT(Text.FromUIntBase(n, 16) = "ffffffffffffffff")
  RETURN 0
END main;
END Main.
```

## Test a network rule and deadline without sleeping

```oberon
MODULE Main;
IMPORT IP := Net.IP, Time, Path;
PROCEDURE main*(): INTEGER;
VAR c: Time.Clock; epoch: Time.Timestamp; start, due, now: Time.Instant;
    delay: Time.Duration; network: IP.Prefix; client: IP.Address; path: STRING;
BEGIN
  ASSERT(Path.Join(Path.POSIX, "/srv", "rules", path) = Path.Ok);
  ASSERT(path = "/srv/rules");
  ASSERT(IP.ParsePrefix("192.0.2.42/24", network));
  ASSERT(IP.Parse("192.0.2.7", client));
  ASSERT(IP.Contains(network, client));
  Time.FromUnixNanos(0, epoch);
  Time.Simulate(c, epoch);
  Time.Now(c, start);
  ASSERT(Time.Milliseconds(250, delay));
  ASSERT(Time.Deadline(start, delay, due));
  ASSERT(Time.Advance(c, delay));
  Time.Now(c, now);
  ASSERT(Time.Expired(now, due))
  RETURN 0
END main;
END Main.
```

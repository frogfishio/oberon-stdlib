# Runnable examples

[Installation](../README.md#install) · [Module guide](../README.md#modules)

Replace `src/main.ob` with **one** complete program below. From the application root run `oberon build . -o demo` followed by `./demo`. Each exits silently with status zero on success. Try `-O` for optimized code. The separate [file example](../README.md#install) prints its result.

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

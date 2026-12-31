# Paths, processes, clocks and networking

[Module index](../README.md#modules) · [Exact signatures](Signatures.md)

These examples are independent call fragments. Import Path, Process, Time and IO directly. Use aliases IP for Net.IP, TCP for Net.TCP, UDP for Net.UDP and S for Net.Status. Check every returned status before using outputs. Managed strings survive reuse of input variables.

## Path

If a component allocation is refused, expect `Path.NoMemory` and an unchanged
result. Implicit STRING allocation failure can still trap.

All operations are lexical. Choose Path.POSIX or Path.Windows regardless of the current OS. Success returns Path.Ok. Errors preserve the result. InvalidFlavor and InvalidPath reject bad input, Unsupported covers unsupported forms and TooLarge rejects excessive output. Never use string cleanup to enforce directory confinement.

| Operation | Example | Result |
|---|---|---|
| `Path.Kind` | `Path.Kind(Path.Windows, "C:/logs", k)` | DriveRoot. Distinguish Plain, PosixRoot, PosixDoubleRoot, DriveRelative, CurrentRoot and ShareRoot before joining. |
| `Path.Clean` | `Path.Clean(Path.POSIX, "/a/./b", s)` | Simplify separators and dot components to /a/b. |
| `Path.Dir` | `Path.Dir(Path.POSIX, "/a/b", s)` | Parent /a. |
| `Path.Base` | `Path.Base(Path.POSIX, "/a/b", s)` | Final component b. |
| `Path.Extension` | `Path.Extension(Path.POSIX, "app.log", s)` | Include the dot in .log. |
| `Path.Join` | `Path.Join(Path.POSIX, "/a", "b", s)` | Produce /a/b. AnchoredChild rejects a rooted child. A relative child may escape via .. |
| `Path.Relative` | `Path.Relative(Path.POSIX, "/a", "/a/b", s)` | Return b. Require fully qualified inputs on one root or expect NotQualified or DifferentRoot. |

## Process

These calls use Process statuses. On Process.Ok the caller receives a retained STRING. Missing, InvalidIndex, InvalidName, Unrepresentable, Unsupported and Failed leave the previous value intact.

| Operation | Example | Result |
|---|---|---|
| `Process.ArgumentCount` | `n := Process.ArgumentCount()` | Number of user arguments, excluding the invocation. |
| `Process.Argument` | `Process.Argument(0, s)` | First user argument. Indices outside 0 through n−1 give InvalidIndex. |
| `Process.ProgramName` | `Process.ProgramName(s)` | Invocation spelling when available. Do not assume an absolute executable path. |
| `Process.Environment` | `Process.Environment("HOME", s)` | Missing differs from an empty value. Empty names, NUL and equals signs give InvalidName. |

## Process.Children

Import `P := Process.Children`. Use a hosted heap on Linux. See the
[runnable example](Examples.md#run-and-collect-a-child) and [signatures](Signatures.md#processchildren).

Give Start an executable path and a count of arguments. The path becomes
argument zero. Only the first `n` entries of `args` follow it. A relative path
resolves in the current directory. There is no PATH lookup or shell expansion.
Start inherits the standard streams and gives the child an **empty environment**.
Use StartWith to choose the streams and pass explicit environment entries.
The environment count must fit the array. Empty names, duplicate names and
embedded NUL are invalid.

**One successful start requires one successful Wait.** A copied Child aliases
the same registry entry. Active reports ownership even if the child has exited.
Wait with a zero timeout polls. Pending leaves the child and previous outcome
intact. Retain the handle after any unsuccessful wait, including after a stop
request. Only Wait returning Ok collects the child and retires every copy.
An abandoned child can retain an OS handle, a zombie and one registry record.
Lookup scans the live children.

| Operation | Example | Contract |
|---|---|---|
| `Process.Children.Start` | `P.Start(c, path, args, n)` | Ok creates one owned child. Busy preserves a live child. Bad counts, empty paths and embedded NUL give Invalid. |
| `Process.Children.StartWith` | `P.StartWith(c, path, args, n, env, m, setup)` | Supply m distinct NAME=value entries. Empty values and additional equals signs are valid. Set input, output and error to Inherit (default) or Discard. |
| `Process.Children.Active` | `P.Active(c)` | TRUE until collection, even after exit. |
| `Process.Children.Wait` | `P.Wait(c, ms, result)` | Zero polls. Accept through Time.MaxWaitMillis. Pending or failure preserves the outcome. Inactive covers zero, collected and stale owners. |
| `Process.Children.Terminate` | `P.Terminate(c)` | Request SIGTERM on Linux. A child can ignore it. |
| `Process.Children.Kill` | `P.Kill(c)` | Request SIGKILL on Linux. Neither stop request reaps or affects grandchildren. |
| `Process.Children.Kind` | `P.Kind(result)` | None before collection, then Exited, Signalled or Unknown. |
| `Process.Children.Code` | `P.Code(result)` | Linux exit byte or signal number. None and Unknown give −1. |
| `Process.Children.Succeeded` | `P.Succeeded(result)` | TRUE only for Exited with code zero. |

Check the launch status before inspecting the outcome. Busy preserves the
existing owner. Missing, Denied, Unexecutable, TooLarge, Exhausted, Unsupported
and Failed create no new child. A refused explicit allocation returns Exhausted
before spawning. An implicit allocation can still trap. A successful launch
can end with exit code 127. If Linux has already discarded the exit status,
Wait returns Ok with Unknown. Only Succeeded confirms a normal zero exit.

## Time

Duration holds nonnegative nanoseconds. Timestamp holds signed Unix nanoseconds. Use Instant values from a single monotonic timeline for deadlines. Boolean calls preserve outputs on FALSE. The clock is a caller-owned value. A copy of a simulated clock advances independently.

| Operation | Example | Contract |
|---|---|---|
| `Time.Nanoseconds` | `Time.Nanoseconds(1, d)` | Construct a duration. Negative inputs fail. |
| `Time.Milliseconds` | `Time.Milliseconds(250, d)` | Reject negative values and scaling overflow. |
| `Time.Seconds` | `Time.Seconds(2, d)` | Same checks in seconds. |
| `Time.InNanoseconds` | `n := Time.InNanoseconds(d)` | Exact count. |
| `Time.InMilliseconds` | `n := Time.InMilliseconds(d)` | Discard fractional milliseconds. |
| `Time.InSeconds` | `n := Time.InSeconds(d)` | Discard fractional seconds. |
| `Time.WaitMillis` | `ms := Time.WaitMillis(d)` | Round up and cap at MaxWaitMillis. Recheck the deadline after waking. |
| `Time.Add` | `Time.Add(a, b, d)` | Reject overflow. |
| `Time.Subtract` | `Time.Subtract(a, b, d)` | Reject negative differences. |
| `Time.FromUnixNanos` | `Time.FromUnixNanos(0, stamp)` | Set the Unix epoch. |
| `Time.UnixNanos` | `n := Time.UnixNanos(stamp)` | Signed wall time. |
| `Time.System` | `Time.System(c)` | Select the system clock, also the default. |
| `Time.Simulate` | `Time.Simulate(c, stamp)` | Set wall time and reset monotonic time to zero. |
| `Time.Now` | `Time.Now(c, start)` | Read a monotonic instant. |
| `Time.Wall` | `Time.Wall(c, stamp)` | Read wall time. The Linux host requires system time at or after the epoch. |
| `Time.SetWall` | `Time.SetWall(c, stamp)` | Simulation only. Leave monotonic time alone. |
| `Time.Advance` | `Time.Advance(c, d)` | Simulation only. Advance both counters together if neither overflows. |
| `Time.Since` | `Time.Since(c, start, d)` | Read now and reject a future start. |
| `Time.Elapsed` | `Time.Elapsed(start, finish, d)` | Reject reversed instants. |
| `Time.Deadline` | `Time.Deadline(start, d, due)` | Reject overflow. |
| `Time.Expired` | `done := Time.Expired(now, due)` | True at and after the deadline. |
| `Time.Remaining` | `Time.Remaining(now, due, d)` | Clamp expired deadlines to zero. |

## Net.IP

Address, Prefix, Endpoint and Octets are values. Checked constructors and parsers return FALSE without changing the destination. Formatters produce managed strings. No DNS or socket is involved.

| Operation | Example | Contract |
|---|---|---|
| `Net.IP.Parse` | `IP.Parse("192.0.2.42", a)` | Bare IPv4 or IPv6 address. |
| `Net.IP.Format` | `s := IP.Format(a)` | Canonical address without port. |
| `Net.IP.Family` | `f := IP.Family(a)` | IPv4 or IPv6. |
| `Net.IP.Equal` | `same := IP.Equal(a, b)` | Compare family and address bits. |
| `Net.IP.ToOctets` | `IP.ToOctets(a, data)` | Copy 16 network-order bytes, zero padding IPv4. |
| `Net.IP.FromOctets` | `IP.FromOctets(IP.IPv4, data, a)` | Use four bytes for IPv4, sixteen for IPv6. Reject unknown families. |
| `Net.IP.MakeEndpoint` | `IP.MakeEndpoint(a, 443, ep)` | Require a port in 0–65535. |
| `Net.IP.ParseEndpoint` | `IP.ParseEndpoint("[::1]:80", ep)` | IPv6 needs brackets. |
| `Net.IP.FormatEndpoint` | `s := IP.FormatEndpoint(ep)` | Include port and IPv6 brackets. |
| `Net.IP.EndpointAddress` | `IP.EndpointAddress(ep, a)` | Copy the address. |
| `Net.IP.Port` | `n := IP.Port(ep)` | Read the numeric port. |
| `Net.IP.ParsePrefix` | `IP.ParsePrefix("192.0.2.42/24", p)` | Clear host bits. |
| `Net.IP.PrefixOf` | `IP.PrefixOf(a, 24, p)` | Accept 0–32 bits for IPv4 or 0–128 for IPv6. |
| `Net.IP.FormatPrefix` | `s := IP.FormatPrefix(p)` | Network address and slash length. |
| `Net.IP.Network` | `IP.Network(p, a)` | Copy the masked network address. |
| `Net.IP.PrefixLength` | `n := IP.PrefixLength(p)` | Count bits. |
| `Net.IP.Contains` | `inside := IP.Contains(p, a)` | A family mismatch is FALSE. |

## Net.TCP

Use fresh or closed Listener and Stream variables. Copies alias the same acquisition. Close each owned resource exactly once, including pending and failed streams. Keep the first failure and check cleanup separately. IO.Busy signals a live destination or incompatible state. IO.Closed may also signal a lost peer on write, which still requires local cleanup. Never spin on IO.WouldBlock. Wait for readiness and retry.

| Operation | Example | Contract |
|---|---|---|
| `Net.TCP.Listen` | `TCP.Listen(l, local, 32)` | IO.Ok acquires a listener. Use positive signed 32-bit backlog and port zero for OS assignment. |
| `Net.TCP.ListenShared` | `TCP.ListenShared(l, local, 32)` | Linux workers bind the same concrete endpoint under the same effective user. Each owns its queue. |
| `Net.TCP.Port` | `TCP.Port(l, port)` | Use the listener port only on IO.Ok. |
| `Net.TCP.Accept` | `TCP.Accept(l, s)` | Only IO.Ok acquires a stream. Empty queue gives IO.WouldBlock. |
| `Net.TCP.CloseListener` | `TCP.CloseListener(l)` | Stop acceptance. Existing streams remain owned. |
| `Net.TCP.Connect` | `TCP.Connect(s, peer)` | IO.Ok owns a connected stream. IO.WouldBlock **also acquires** a stream, pending completion. |
| `Net.TCP.Finish` | `TCP.Finish(s)` | After writable or error notification, wait again on IO.WouldBlock. Close on terminal failure. |
| `Net.TCP.SetNoDelay` | `TCP.SetNoDelay(s, TRUE)` | Disable Nagle on a connected stream. Pending or failed streams give Busy. |
| `Net.TCP.LocalPort` | `TCP.LocalPort(s, port)` | Read the local port on IO.Ok. |
| `Net.TCP.ReadSome` | `TCP.ReadSome(s, buf, 0, LEN(buf), n)` | Consume only n bytes. IO.End means peer write EOF. |
| `Net.TCP.WriteSome` | `TCP.WriteSome(s, buf, pos, left, n)` | Advance by n only. Retry the unsent suffix. |
| `Net.TCP.ShutdownWrite` | `TCP.ShutdownWrite(s)` | End local writes while continuing to read. |
| `Net.TCP.Close` | `TCP.Close(s)` | Release the stream and its registrations. |
| `Net.TCP.Watch` | `TCP.Watch(events, s, TCP.Readable, 1)` | Borrow a Host.Events set. Use a unique positive token. IO.Busy after a failed Finish: close the stream. |
| `Net.TCP.Modify` | `TCP.Modify(events, s, TCP.Both, 1)` | Change interest to Readable, Writable or Both. On macOS call it [seldom](#modify-on-macos). IO.Busy after a failed Finish: close the stream. |
| `Net.TCP.Unwatch` | `TCP.Unwatch(events, s)` | Remove interest and retain the stream. |
| `Net.TCP.WatchListener` | `TCP.WatchListener(events, l, 2)` | Request readable notifications for acceptance. |
| `Net.TCP.UnwatchListener` | `TCP.UnwatchListener(events, l)` | Remove interest and retain the listener. |

Byte arrays are borrowed per call. Invalid byte ranges give IO.InvalidRange and zero progress. A valid zero request on a connected stream succeeds. A positive request may be short. All non-success transfer results report zero bytes. A wakeup only permits another attempt.

## Net.UDP

A Socket owns a binding on IO.Ok. A copied socket does not extend its lifetime. Caller buffers use zero-based byte offsets and counts. IO.WouldBlock means wait before retrying. Empty datagrams are valid.

| Operation | Example | Contract |
|---|---|---|
| `Net.UDP.Bind` | `UDP.Bind(sock, local)` | Use a fresh or closed socket. Port zero requests an ephemeral port. |
| `Net.UDP.Port` | `UDP.Port(sock, port)` | Only IO.Ok replaces the destination. |
| `Net.UDP.SendTo` | `UDP.SendTo(sock, peer, buf, 0, used)` | Send one whole datagram. Reject port zero or bad ranges with IO.InvalidRange, family mismatch with WrongFamily and excessive sizes with TooLarge. |
| `Net.UDP.ReceiveFrom` | `UDP.ReceiveFrom(sock, buf, 0, LEN(buf), peer, n)` | IO.Ok and IO.Truncated publish the sender and copied count. Truncation consumes the datagram and discards the excess. Other outcomes give n = 0. |
| `Net.UDP.Close` | `UDP.Close(sock)` | Release the binding. Stale identities give IO.Closed. |
| `Net.UDP.Watch` | `UDP.Watch(events, sock, UDP.Readable, 3)` | Borrow a Host.Events set. Use a unique positive token. A socket that is in the set already gives IO.InvalidRange. |
| `Net.UDP.Modify` | `UDP.Modify(events, sock, UDP.Both, 3)` | Change interest to Readable, Writable or Both. On macOS call it [seldom](#modify-on-macos). |
| `Net.UDP.Unwatch` | `UDP.Unwatch(events, sock)` | Remove interest and retain the socket. Close removes it too. |

## Modify on macOS

This concerns `Net.TCP.Modify` and `Net.UDP.Modify` alike. Call them seldom. Seen with Oberon 1.4.0 and 1.4.2 on
macOS: a connection or socket that is ready and gets a `Modify` after every wait is not reported, however often you
wait, even if the interest really changes. So call `Modify` only when the interest changes, and take what is ready
before you change it again. If `Modify` gives `IO.Failed`, the resource may no longer be watched: call `Unwatch` and
then `Watch`. `IO.Busy` for a connection means that its `Finish` has failed: call `Close`.

## Net.Status

Use these only at the checked host boundary. TCP and UDP callers already receive library statuses.

| Operation | Example | Contract |
|---|---|---|
| `Net.Status.FromHost` | `st := S.FromHost(code)` | Translate a non-transfer host outcome. Unknown codes give IO.ProviderError. |
| `Net.Status.Transfer` | `st := S.Transfer(code, requested, TRUE, n)` | TRUE selects reading. Impossible counts become zero with IO.ProviderError. A positive request with zero successful progress gives IO.NoProgress. Read EOF gives IO.End. |

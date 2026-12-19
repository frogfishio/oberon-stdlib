# Time

Use an Instant for a point on a monotonic clock, a Duration for an interval
and a Timestamp for a wall reading. All three are opaque value records.
A Clock owns its state. No allocation, shared simulation switch or sleep is
required. The Linux profile binds Host through oberon-host in the test workspace.

## A timeout

```oberon
VAR now, due: Time.Instant; delay: Time.Duration;
BEGIN
  ASSERT(Time.Milliseconds(250, delay));
  Time.Now(clock, now);
  ASSERT(Time.Deadline(now, delay, due));
  (* Later, sample once for a whole batch of decisions. *)
  Time.Now(clock, now);
  IF Time.Expired(now, due) THEN Cancel END
```

Pass clock as a read-only Time.Clock parameter. Use a VAR parameter only
for a procedure that controls the clock. Check Boolean results and handle
failure in production code. Every FALSE leaves outputs and clock unchanged.

## Contract

- Nanoseconds, Milliseconds and Seconds take an INTEGER and a VAR Duration.
  Durations span 0 through 9223372036854775807 ns. Negative inputs and
  overflow fail. InNanoseconds is exact. InMilliseconds and InSeconds
  discard fractional units. Add and Subtract take two durations and a
  VAR Duration and reject results outside the same range.
- WaitMillis(d) converts a duration to a bounded host wait: the smallest
  whole number of milliseconds not shorter than d, capped at MaxWaitMillis
  (2147483647). Rounding up avoids waking before a deadline. A capped wait
  wakes early, so recompute the remaining time after every wake. This is the
  only saturating conversion. Use InMilliseconds for exact truncation.
- Now(clock, instant) samples monotonic time. Elapsed(start, finish, d)
  rejects reversed instants. Since(clock, start, d) samples once and
  applies Elapsed. Equal readings are legal, including on the system clock.
- Deadline(start, delay, due) checks addition. Expired(now, due) includes
  equality. Remaining(now, due, d) clamps at zero. The caller must keep
  instants on one timeline. Their type excludes wall time but carries no
  clock identity. Discard old deadlines after resetting a simulation.
- Wall(clock, stamp) samples civil time. FromUnixNanos(n, stamp) and
  UnixNanos(stamp) convert signed 64-bit nanoseconds since the Unix epoch,
  including pre-epoch values. System reads inherit Host's trap policy
  for unavailable or unrepresentable readings, including pre-epoch host
  time. Nanosecond units imply no minimum clock resolution.
- A default Clock or System(clock) selects host reads. Simulate(clock, stamp)
  starts at monotonic zero and the supplied wall timestamp. Reads never
  advance simulation. Advance(clock, step) moves both readings only if both
  fit. SetWall(clock, stamp) can jump in either direction without moving
  monotonic time. Both operations return FALSE on system clocks. Copying
  a simulated clock creates an independent snapshot.

A timeout loop converts the remaining time once per wake:

```oberon
Time.Now(clock, now);
WHILE ~Time.Expired(now, due) & ~Ready() DO
  Time.Remaining(now, due, left);
  status := Events.Wait(set, Time.WaitMillis(left), cookie, flags);
  Time.Now(clock, now)
END
```

## Review decisions · 18 December 2026

- **Units.** Nanoseconds, Milliseconds and Seconds cover the host clocks
  and wait arguments. Microseconds, minutes and hours are not added until a
  client needs them; `Seconds(300, d)` already expresses five minutes.
- **Refusal versus saturation.** Construction and arithmetic refuse and
  preserve outputs. Remaining clamps at zero because an expired deadline
  has no time left. WaitMillis saturates because a wait argument is only an
  upper bound for one blocking call. There is no saturating Add or Deadline.
  Represent "no deadline" by its absence, not a maximal Duration, since
  Deadline(now, maximum) fails once monotonic time has advanced.
- **Monotonic versus wall.** Instants only come from Now and Deadline, so
  they stay within 0 … 9223372036854775807 and Elapsed, Remaining and
  Deadline cannot overflow. Timestamps are signed and carry no arithmetic:
  measuring intervals with civil time is wrong when the wall clock jumps.
  Checked civil arithmetic belongs to DateTime on Unix seconds and nanos.
- **Negative durations.** Duration stays nonnegative. Signed offsets such as
  UTC offsets belong to DateTime. A reversed reading is a refusal, never a
  negative interval.

Calendar rules, time zones, sleeping and event scheduling belong outside
this module. See the [acceptance cases](TIME-TESTS.md).

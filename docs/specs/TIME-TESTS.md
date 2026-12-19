# Time acceptance cases

Run `bosun time` at the repository root (arguments as in the [README](../../README.md#running-the-tests)). The public client uses the compiler platform and no test shim.
It runs unoptimized and with `-O`.

| Case | Required observation |
| --- | --- |
| Units | 1,999,999,999 ns yields 1 s and 1,999 ms. Negative inputs and the first overflowing whole seconds and milliseconds preserve the previous result. |
| Arithmetic | Exact maximum plus zero succeeds. Overflow and negative differences fail atomically. Equal operands subtract to zero. |
| Deadlines | Zero delay expires immediately. A two-nanosecond deadline has one nanosecond left after one step and zero at and after expiration. Reversed elapsed readings preserve output. |
| Injection | A consumer reads the supplied clock. A rollback from 101 to −50 ns leaves the deadline unchanged. Three steps yield 3 ns elapsed and wall −48. A copied clock stays at its initial readings. |
| Limits | With wall at maximum, a failed step leaves ticks at zero. Starting wall at minimum and advancing by maximum yields −1. The next step and deadline overflow leave both readings and the previous deadline intact. |
| Native | Bracket the Unix reading with Host.Wall. Check 1,000 nondecreasing readings and bound elapsed nanoseconds by inner and outer Host.Monotonic intervals. System clocks reject simulation controls. |
| Vectors | tests/time/check.capt generates 58 calls from exact decimal integers: Nanoseconds, Milliseconds and Seconds at minimum, −1, 0, 1, the largest exact input, the first overflow and maximum; InMilliseconds, InSeconds and WaitMillis at unit edges, 2147483647 ms ± 1 ns and maximum; Add and Subtract at maximum; FromUnixNanos round trips at both extremes. Refusals preserve a sentinel. |
| Waits | A 2.5 ms deadline needs waits of 3 ms, then 1 ms after 2 ms, then 0 once expired. The longest Duration caps at MaxWaitMillis. |
| Types | Compile a valid Expired call, then reject a Timestamp or Duration in the Instant slot and direct access to the private tick count. |

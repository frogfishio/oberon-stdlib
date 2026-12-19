# Math

Use Min and Max directly. For a calculation that can fail, pass the
destination last and check the Boolean result. FALSE leaves that destination
unchanged. Scalar inputs are read by value, so updating a running total with
`Math.Add(total, delta, total)` is supported. No operation allocates.

## Signed 64-bit integers

MinInt and MaxInt are the inclusive limits −2^63 and 2^63−1.

| Call | Contract |
| --- | --- |
| Min(a, b), Max(a, b) | Return the lesser or greater INTEGER. Equal operands are valid. |
| Clamp(x, low, high, result) | Restrict x to the inclusive interval. Equal bounds give that value. Reversed bounds fail. |
| Abs(x, result) | Fail only for MinInt, whose magnitude exceeds MaxInt. |
| Add(a, b, result), Subtract(a, b, result), Multiply(a, b, result) | Fail if the exact mathematical result is outside the INTEGER range. |
| Divide(a, b, result) | Euclidean DIV. Fail on zero divisor or MinInt divided by −1. |
| Modulo(a, b, result) | Euclidean MOD. Fail only on zero divisor. MinInt modulo −1 succeeds with zero. |

The quotient and remainder satisfy a = b × quotient + remainder in exact
arithmetic, with 0 ≤ remainder < |b|. For example, −7 divided by −3 gives
3 with remainder 2. Multiplication checks both signs before forming a
product. For a negative times a positive, the smallest valid negative operand
is the ceiling of MinInt divided by the positive operand.

## Binary64 REAL

IsFinite(x) excludes infinities and NaN. ClampReal(x, low, high, result)
requires three finite inputs and ordered bounds. An in-range x retains its
sign, including negative zero.

Floor(x, result), Ceil(x, result), Trunc(x, result) and Round(x, result)
convert REAL to INTEGER. They round toward negative infinity, toward
positive infinity, toward zero and to nearest with ties away from zero,
respectively. At −2.5 the four answers are −3, −2, −2 and −3.

All four reject NaN, infinities and values outside [−2^63, 2^63).
The upper bound is exclusive because FLT(MaxInt) rounds up to 2^63.
Near these endpoints every representable binary64 value is integral.
Round compares the absolute fractional part to 0.5 directly so a value
just below a tie cannot round up through an intermediate addition.

The compiler's built-in ABS and FLOOR remain available for callers that
want their trap behavior.

## Elementary functions

```oberon
distance := Math.Sqrt(dx * dx + dy * dy);
heading := Math.Atan2(dy, dx);
x := r * Math.Cos(heading); y := r * Math.Sin(heading);
growth := Math.Pow(1.0 + rate, years);
IF ~Math.IsFinite(growth) THEN ReportOverflow END
```

Sqrt, Exp, Log, Sin, Cos, Tan, Atan2(y, x) and Pow(x, y) take and return
binary64 REAL and follow IEEE 754 arithmetic like the REAL operators: they
never trap, allocate or keep state. An invalid operand gives NaN, a pole
gives a signed infinity, overflow gives a signed infinity and underflow a
signed zero or subnormal. Test with IsFinite, or `x # x` for NaN, where a
caller must reject those outcomes. Angles are radians. Every NaN operand
gives NaN except where pow defines 1.

The pinned compiler and platform provide no elementary intrinsics or Host
math bindings, so the library computes them in Oberon. Sqrt uses exact
integer arithmetic and one rounding. The others carry over the reviewed
FreeBSD msun (Sun fdlibm) algorithms and coefficients operation for
operation, including Payne–Hanek reduction for large angles. The compiler
emits no fused or reassociated REAL operations, so optimized and
unoptimized builds produce the same bits.

### Accuracy

Error is |computed − exact| in units of the binary64 spacing at the exact
value, with the subnormal spacing below 2^−1022.

| Function | Domain | Contract | Measured maximum |
| --- | --- | --- | --- |
| Sqrt(x) | x ≥ 0 | Correctly rounded | 0.5000 |
| Exp(x) | all REAL | < 1 ulp | 0.8288 |
| Log(x) | x ≥ 0 | < 1 ulp | 0.6830 |
| Sin(x), Cos(x), Tan(x) | all finite REAL | < 1 ulp | 0.7519, 0.7278, 0.7554 |
| Atan2(y, x) | all REAL pairs | < 2 ulp | 1.2770 |
| Pow(x, y) | see special cases | < 1 ulp | 0.7925 |

Measured maxima cover the suite domains plus 20,000 to 30,000 extra seeded
inputs per function, checked against a 90-digit decimal reference. Atan2
inherits the rounding of y/x before the arctangent, so its bound is 2 ulp.
Exact results stay exact where the table below says so, and an exactly
representable integer power such as Pow(3.0, 20.0) or Pow(10.0, 22.0) is
returned exactly.

### Special operands

| Call | Result |
| --- | --- |
| Sqrt(±0), Sqrt(+∞) | ±0, +∞ |
| Sqrt(x < 0), including −∞ | NaN |
| Exp(±0), Exp(+∞), Exp(−∞) | 1, +∞, +0 |
| Exp(x > 709.782712893384), Exp(x < −745.1332191019411) | +∞, +0 |
| Log(±0), Log(1), Log(+∞) | −∞, +0, +∞ |
| Log(x < 0), including −∞ | NaN |
| Sin(±0), Tan(±0), Cos(±0) | ±0, ±0, 1 |
| Sin, Cos or Tan of ±∞ | NaN |
| Atan2(±0, +0), Atan2(±0, x > 0) | ±0 |
| Atan2(±0, −0), Atan2(±0, x < 0) | ±π |
| Atan2(y < 0, ±0), Atan2(y > 0, ±0) | −π/2, +π/2 |
| Atan2(±y, +∞), Atan2(±y, −∞) for finite y > 0 | ±0, ±π |
| Atan2(±∞, finite x) | ±π/2 |
| Atan2(±∞, +∞), Atan2(±∞, −∞) | ±π/4, ±3π/4 |
| Pow(x, ±0) for any x, Pow(+1, y) for any y | 1, even for NaN |
| Pow(−1, ±∞) | 1 |
| Pow(finite x < 0, finite non-integer y) | NaN |
| Pow(±0, odd integer y < 0), Pow(±0, other y < 0) | ±∞, +∞ |
| Pow(±0, odd integer y > 0), Pow(±0, other y > 0) | ±0, +0 |
| Pow(x, −∞) for \|x\| < 1, \|x\| > 1 | +∞, +0 |
| Pow(x, +∞) for \|x\| < 1, \|x\| > 1 | +0, +∞ |
| Pow(−∞, odd integer y < 0), Pow(−∞, other y < 0) | −0, +0 |
| Pow(−∞, odd integer y > 0), Pow(−∞, other y > 0) | −∞, +∞ |
| Pow(+∞, y < 0), Pow(+∞, y > 0) | +0, +∞ |

Results of Atan2 lie in [−π, π] and carry the sign of y. The quadrant
follows the signs of both operands, including signed zeros. π denotes the
binary64 value nearest π.

See the [acceptance tests](MATH-TESTS.md).

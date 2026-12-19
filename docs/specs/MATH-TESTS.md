# Math acceptance tests

Run `bosun math` at the repository root (arguments as in the [README](../../README.md#running-the-tests)). Two native clients import the public module.

## Direct calls

- Compare both INTEGER extremes in both orders. Clamp below, inside and
  above an interval. Equal bounds succeed and reversed bounds preserve
  the previous value. Abs fails for MinInt and accepts −MaxInt.
- Reuse an operand as the output across successes and failures. MinInt
  divided by −1 fails while the corresponding remainder succeeds with zero.
- Check negative zero by its reciprocal after clamping. Reject reversed
  REAL bounds and nonfinite inputs. The largest finite binary64 passes
  IsFinite. NaN, either infinity, FLT(MaxInt) and the value immediately
  below MinInt fail all conversions without overwriting the output.
- Round both signs of 2.5 and the binary64 neighbors of ±0.5. Accept
  MinInt and the last representable number below 2^63.

## Independent numeric checks

The generator in `tests/math/check.capt` builds a disposable client with expected values
computed using unbounded integers and exact fractions. Nothing
from the generator runs in the library.

- For 369 operand pairs check Add, Subtract, Multiply, Divide and Modulo.
  Compare both success and output, including a sentinel on failure.
  Include zero, both extremes, neighbors of the square-root overflow
  threshold, negative divisors and both sides of product limits.
- For 42 REAL inputs check Floor, Ceil, Trunc and Round. Include signed
  zeros, the smallest subnormals, exact half-integers, adjacent binary64
  values and the loss of fractional precision at large magnitudes.

## Elementary functions

The suite stages the compiler platform because the measuring clients
import SYSTEM and Host. Math itself imports neither.

- A heap-free client, built with and without optimization, checks signed
  zeros, all four Atan2 quadrants, Pythagorean Sqrt, NaN results, poles
  and the symmetry of Sin and Cos at ±1E300.
- A generated client checks that the compiler converts each of the 99
  REAL literals in `src/Math/Elementary.ob` to the encoding printed in
  its fdlibm comment. The generator first checks the comment against
  a correctly rounded conversion.
- A measuring client reads operand encodings from a file and writes the
  result encodings. Optimized and unoptimized builds must agree bit for
  bit. the measurement in `tests/math/check.capt`
  then checks:
  - 167 special operands bit for bit against tables transcribed from
    IEEE 754-2019 §9.2 and C17 Annex F, any NaN matching NaN;
  - about 29,000 seeded samples against a 90-digit decimal reference.
    Sqrt must be correctly rounded, proved with exact rational bounds.
    Atan2 must stay below 2 ulp and the others below 1 ulp. Integer
    powers below 2^53 must be exact.

The samples cover every binade of Sqrt and Log by encoding, including
subnormals, perfect squares and their neighbours, values near 1, the Exp
overflow and underflow thresholds, angles in the primary, medium and
Payne–Hanek ranges, neighbours of k·π/2 for k < 400, the classic hardest
reduction 6381956970095103·2^797, all Atan2 quadrants with ratios from
2^−160 to 2^160 and the 2^±64 cutoffs, and Pow over bases near 1 with
exponents up to 2^40, subnormal bases, negative bases with integer
exponents and the 1024 and −1075 limits. The report records the worst
case per function and how often the host libm gives the same bits.

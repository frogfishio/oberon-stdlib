# Limits

What a caller can run into comes first, then the other numbers of our own, which nobody meets, and last what a format, a system or
a standard fixes, in groups. The numbers under "Value" are those in the code. Where a number was chosen and not measured, its
reason says so.

What you set yourself is not here: the capacity of `Arena.Open`, the limit of a `Bytes.Builder` or `Text.Builder`, `maxBytes` of
`IO.Files.ReadAll` and `Copy`, and the limits of `IO.Directories.Walk`. These have no hidden upper end but the memory.

# What a caller can meet

## longest-line
- Value: 4096
- Why: `IO.Files.Lines` and `IO.Memory.Lines` keep the line in a reader of a fixed size, so that input without a line end cannot
  fill the memory. The number itself was chosen, not measured. It is enough for a settings file, but not for a line of data such
  as JSON, which can be much longer.
- At the limit: `TooLong`, once, and the text stays as it was. The next `NextText` goes on with the line after it. `IO.Lines.Text`
  and `IO.Lines` take an array of yours in place of these 4096 bytes, and `Text.Lines` cuts a text in memory without a limit.

## width-of-a-field
- Value: 4096
- Why: `TextField`, `Int` and `Fixed` of `Text.Fmt` give a STRING and have no room that you set. A width that was computed
  wrongly, or that a stranger chose, must not fill the memory with spaces. The number was chosen, not measured. It is at most
  16384 bytes.
- At the limit: `InvalidWidth`. The content itself may be longer and is never cut. `AppendText`, `AppendInt` and `AppendFixed`
  take any width that fits in their builder.

## places-behind-the-point
- Value: 18
- Why: **this is a stopgap.** Nobody wrote down a reason, and more places are planned for 1.2. A REAL is exact to 15 to 17 digits,
  so 18 places are enough for numbers around 1, and an array of 329 bytes holds every result. For a very small number they are too
  few: 1.0E-20 becomes 0 with 18 zeros behind the point.
- At the limit: `FixedBytes` gives -1, and `Text.Fmt` gives `InvalidPrecision`. `FormatBytes` writes any REAL in full, with an
  exponent where that is shorter.

## arenas-with-bounds
- Value: 128, 16, 4096, 256
- Why: before version 1.0 every arena had these bounds: 128 open ones, 16 marks at a time, and 256 pages of 4096 bytes, which are
  1 MiB. They came from tables of a fixed size. `Open` has none of them today. `OpenBounded` keeps them for programs that relied
  on them. The page is still 4096 bytes: larger ones would waste more in small arenas, and crossing from one to the next was not
  measurable.
- At the limit: `OpenBounded` gives `InvalidCapacity` for more bytes and `NoSlots` for more arenas, and `Mark` gives `TooDeep`.
  Take `Open`.

## row-of-a-hex-dump
- Value: 4294967295, 16
- Why: a row has 16 bytes, as with other dump programs, and its offset has eight digits, which end there.
- At the limit: `HexPrefix` gives -1 and writes nothing. So a dump of a file cannot go beyond 4 GiB in this form. A call for
  longer offsets is planned for 1.2.

## characters-of-a-real
- Value: 10000000000000000, 100000000000000000
- Why: the reader of a REAL counts characters and digits of the exponent in an INTEGER. If it stops at 10^16 characters and lets
  the exponent stand still at 10^17, no sum of the two can overflow, and the result is still exact.
- At the limit: `InvalidRange` for more characters. That many take months to read. A larger exponent gives `Overflow` or 0, which
  is right for every number that short.

## longest-wait
- Value: 2147483647
- Why: the calls of the system that wait take milliseconds in 32 bits with a sign. It is about 24 days.
- At the limit: `Time.WaitMillis` gives this number for any longer time, and `Process.Children.Wait` gives `Invalid` for one. Look
  at the clock and wait again.

## spans-of-time
- Value: 9223372036854775807, 1000000, 1000000000
- Why: `Time` counts nanoseconds in an INTEGER, a million in a millisecond and a thousand million in a second. That reaches 292
  years, and from 1970 to the year 2262.
- At the limit: the call gives FALSE and the result stays as it was.

## largest-text
- Value: 2305843009213693951
- Why: a character takes up to four bytes of UTF-8, and this is a quarter of the largest INTEGER. So the size in bytes of any text
  can be counted.
- At the limit: `TooLarge` or FALSE. No computer has the memory to get there.

## bases
- Value: 2, 36
- Why: ten digits and twenty-six letters.
- At the limit: `InvalidBase`, or -1 where a call gives a length. `Text.FromIntBase` and `FromUIntBase` have no way to refuse, so
  another base stops the program there.

## hexadecimal-digits
- Value: 16
- Why: an INTEGER has 64 bits, which are sixteen digits of four bits.
- At the limit: `Bytes.Builder.PutHex` stops the program for a count that is not from 1 to 16.

# Our own, which nobody meets

## blocks-for-copying
- Value: 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 4096, 16384
- Why: bytes and characters go through an array on the stack or in the record of a reader, block by block. A BYTES value takes a
  whole array, so the end of a part goes through arrays of 512, 256, 128 and so on down to 1 byte, each at most once. 128
  characters of a text are at most 512 bytes. None of these sizes was measured against others. **The 512 and 4096 for files are
  stopgaps**, to be measured for 1.2. The 512 bytes of the console, of reading and replacing a whole file and of the line readers,
  and the 4096 of `IO.Files.Copy`, mean one call of the system for each block, so they matter most for large files. A character 0X
  ends a block in `Text.Decode` and `Text.Substr`, so with one in every few characters they are about as fast as in 1.0.0.
- At the limit: nothing happens. The next block begins.

## table-of-handles
- Value: 32
- Why: open arenas, files and line readers are kept in 32 trees, by the number in the handle. It takes up to 58 more steps to find
  one, since a number has 63 bits and the table uses 5 of them. More trees would save a step each time their number is doubled.
- At the limit: there is none. As many can be open as the memory and the system allow.

## marks-in-one-step
- Value: 16
- Why: an arena has room for its first 16 marks and gets more room 16 at a time. Most programs never need the second step.
- At the limit: nothing happens. `Mark` gives `NoMemory` if the system has none.

## digits-that-are-looked-at
- Value: 6, 66, 67
- Why: these are the characters that `Text` looks at in a number or in true and false. A number in base 2 has up to 64 digits. One
  more is always too many, so what follows cannot change the answer. A sign and a zero in front make 67, and 66 without the sign.
  `false` has five letters, and a sixth is already wrong.
- At the limit: nothing a caller can meet. The status and the place of the first error are those of the whole text.

## arithmetic-for-reals
- Value: 768, 118, 60, 32, 9
- Why: `Text.Real` reads and writes with whole numbers of up to 118 parts of 32 bits. A number that lies in the middle between two
  REALs has at most 768 digits, so more digits only have to say whether anything comes after them. The largest number that this
  needs has 3,629 bits, and 118 parts hold 3,776. A quotient has fewer than 61 bits. Nine digits at a time still fit in one part.
- At the limit: nothing a caller can meet. The result is exact for a text of any length up to the bound above.

## start-of-random
- Value: 16
- Why: seeds that are close to each other, such as 1 and 2, differ in few bits. So many steps are thrown away after `Seed`, so
  that the first numbers do not look alike. Nobody wrote down why it is 16. It can no longer change, because each seed must go on
  to give the same numbers.
- At the limit: nothing a caller can meet.

# Fixed by the numbers of the machine

## whole-number
- Value: 9223372036854775807, 9223372036854775806, 9223372036854775808.0, 64
- Why: an INTEGER has 64 bits with a sign. Lines, bytes, entries and the numbers inside handles are counted in it. 2^63 is the
  first REAL that does not fit.
- At the limit: `NumberOverflow`, `IdentityExhausted`, `TooLarge` or FALSE, as the text of the call says. A counter that goes up
  by one a thousand million times a second takes 292 years to get there.

## digits-of-a-whole-number
- Value: 10, 20, 64, 65
- Why: the lowest INTEGER is a minus sign and 19 digits in base 10, and a minus sign and 64 digits in base 2. A UINT64 has 64 in
  base 2.
- At the limit: an array of this size always has enough room. A shorter one gives -1 if the number does not fit.

## fields
- Value: 2, 4, 8, 255, 32768, 32767, 65535, 2147483648, 2147483647, 4294967295
- Why: fields of 1, 2, 4 and 8 bytes, and the smallest and largest numbers that they hold with a sign and without.
- At the limit: a write gives FALSE for a number that does not fit, and nothing is written. A read gives `NeedMore` or FALSE for
  too few bytes.

## real-number
- Value: 1074, 971, 309, 323, 0.5
- Why: IEEE 754 with 64 bits. A REAL is a whole number of up to 53 bits times a power of 2 from -1074 to 971. 10^309 is too large
  in any case, and what is below 10^-323 by a power of ten is nearer to 0. `Round` goes to the nearest whole number from a
  fraction of 0.5 on.
- At the limit: `Overflow` for a text whose number is too large, and 0 for one that is too small. FALSE or `NonFinite` where a
  call needs a finite number.

## largest-real
- Value: 1.7976931348623157E+308
- Why: this is the largest number of IEEE 754 with 64 bits.
- At the limit: a larger result is infinity. `Math.IsFinite` gives FALSE for it, `Text.Fmt` gives `NonFinite`, and `FormatBytes`
  gives -1.

## digits-of-a-real
- Value: 24, 329, 17, 100, 10
- Why: 17 digits are enough to tell any two REALs apart. With a sign, a point and an exponent of up to three digits that is at
  most 24 bytes, such as -2.2250738585072014e-308. With 18 places the largest REAL takes a sign, 309 digits, a point and the
  places, 329 bytes.
- At the limit: an array of this size always has enough room. A shorter one gives -1 if the number does not fit.

## elementary-functions
- Value: 709.782712893384, 745.1332191019411, 0.5, 66, 20, 8, 4, 3, 16, 49, 1043333120, 1048576, 1071001154, 1071382528,
  1071644672, 1072010280, 1072693247, 1072693248, 1082532651, 1083179008, 1083231232, 1105199104, 1128267776, 1139802112,
  1141899264, 2146435072
- Why: `Math` follows fdlibm of Sun Microsystems, operation by operation. The large whole numbers are the upper 32 bits of a REAL:
  they say from where on another formula is used, such as 1082532651 for 708.39. `Exp` is too large for a REAL above 709.78 and 0
  below -745.13. For the sine of a large number 2/pi is kept in 66 pieces of 24 bits, and the work on it has room for 20.
- At the limit: infinity, 0 or NaN, as IEEE 754 says. Between the formulas nothing can be seen.

# Fixed by a standard or a format

## varint
- Value: 128
- Why: each byte of such a number has seven bits, and the eighth says that more follow, as in Protocol Buffers.
- At the limit: `Overflow` for more than 64 bits, and `NonCanonical` for one that is longer than it needs to be.

## utf-8
- Value: 2, 3, 4
- Why: RFC 3629. A character beyond ASCII takes two, three or four bytes.
- At the limit: `Malformed` for bytes that are not UTF-8.

## letters-of-ascii
- Value: 25, 65, 97
- Why: `A` is 65, `a` is 97, and the last letter comes 25 after the first.
- At the limit: every other character stays as it is, also letters such as É.

## addresses
- Value: 4, 15, 16, 32, 128
- Why: an address of IPv4 has 4 bytes, one of IPv6 has 16 (RFC 791, RFC 4291), and the length of a network counts their bits.
- At the limit: FALSE for a longer network.

## text-of-an-address
- Value: 3, 4, 5, 7, 8, 10, 12, 14, 16, 45, 48, 49, 53, 128, 255, 65535
- Why: RFC 4291 and RFC 5952. IPv6 has eight groups of up to four digits in base 16, and the last two can be written as four
  numbers up to 255. The longest text has 45 characters, 49 with the length of a network, and 53 with brackets and a port of five
  digits. What we write has up to 39 characters, and 48 with two brackets, a colon, a port and a 0X. Ten bytes of 0 and two of 255
  stand before an address of IPv4 inside IPv6.
- At the limit: FALSE. No address is longer.

## ports
- Value: 65535
- Why: a port has 16 bits (RFC 768, RFC 9293).
- At the limit: FALSE.

## udp-message
- Value: 65527, 65507
- Why: the length of a message has 16 bits and counts the 8 bytes of its own head (RFC 768). With IPv4 the 20 bytes of the head of
  IP count too (RFC 791). The larger messages of RFC 2675 for special networks are not supported.
- At the limit: `TooLarge`, and nothing is sent. The system may allow less, with the same status.

# Fixed by the system

## beginning-of-a-path
- Value: 2, 4
- Why: a drive of Windows is a letter and a colon, and a path that begins like `\\?\` or `\\.\` goes past the usual rules. The
  names `.` and `..` have one and two characters.
- At the limit: `Unsupported` for a path of that kind, and `InvalidPath` where a call needs a real name.

## standard-streams
- Value: 3
- Why: a program begins with three: input, output and the output for errors.
- At the limit: nothing a caller can meet.

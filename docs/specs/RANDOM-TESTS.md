# Random acceptance tests

Run `bosun random` at the repository root (arguments as in the [README](../../README.md#running-the-tests)). The runner builds two native clients in a temporary workspace.

1. Seed 42 starts with 8164166266908960033, 5946756016984646097,
   5205057748083364608 and 6051908220467303853. Replaying and interleaving
   streams must preserve those values. Compare 10,000 draws after copying.
2. Zero and minimum INTEGER bounds preserve the sentinel and stream.
   Check one and the exclusive range for bounds 1 through 10,000.
3. After four draws from seed 42, bound 4611686018427387905 rejects
   3664235745492603565 and accepts 6097779195300553890. Expect
   1486093176873165985 and then Next equal to 6185817756415152224.
4. A singleton stays unchanged and consumes nothing. Shuffling 0 through 9
   from seed 42 produces 8, 2, 5, 4, 7, 6, 1, 0, 9, 3 in both array types.
   Both next readings must equal 4460040621222863532.
5. The second client checks six seeds against an independent model
   using unsigned arithmetic and simultaneous state updates. Include both
   INTEGER extremes, a high-word-only seed, powers of two, maximum bound
   and repeated draws with almost half the input range rejected.
6. The second client also replays five permutations from the model,
   lengths 2, 3, 52, 257 and 1,000 with seeds including the minimum
   INTEGER. Both array types must match position by position, BYTE values
   modulo 256, and the next draw must agree. The model's shuffle of 0
   through 9 from seed 42 reproduces item 4 independently.

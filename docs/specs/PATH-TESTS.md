# Path · acceptance cases

17 December 2026 · [API](PATH.md) · Native Linux checks

Use an independent importing client. P denotes Path.POSIX and W denotes Path.Windows.
Backslashes below are literal path characters. Use raw STRING fixtures for Windows paths.
Initialize each result to "keep" and kind to an unrelated sentinel. Require Ok for every successful
value, including empty output. On every rejection preserve the output and all input values.

## Roots and cleaning

| ID | Input | Required result |
|---|---|---|
| P01 | P and W, empty input | Kind Plain, Clean and Base ".", Dir ".", Extension empty. IO.Files still rejects an empty path. |
| P02 | P `/`, `//`, `///` | PosixRoot, PosixDoubleRoot, PosixRoot. Clean gives `/`, `//`, `/`. |
| P03 | P `//host///a/../b/` | `//host/b`. No interpretation as a Windows share. |
| P04 | P `/../../a/./b/../` | `/a`. No parent escapes root. |
| P05 | P `../../a/../b`, `a/../../b`, `a/..` | `../../b`, `../b`, `.`. |
| P06 | P `C:\dir\file.txt` | Plain. Clean and Base preserve the whole spelling. Extension ".txt". |
| P07 | W `C:logs`, `\logs`, `C:\logs` | DriveRelative, CurrentRoot, DriveRoot respectively. All three stay distinct after Clean. |
| P08 | W `C:`, `C:foo/..`, `C:../a` | `C:.`, `C:.`, `C:..\a`. No inserted separator after the colon. |
| P09 | W `d:/a\\b/../c/` | `d:\a\c`. Preserve drive case. |
| P10 | W `\..\x` and `C:\..\..\x` | `\x` and `C:\x`. |
| P11 | W `//srv/share`, `\\srv\share\..\..\x` | ShareRoot. Clean to `\\srv\share\` and `\\srv\share\x`. |
| P12 | W `\\srv`, `\\srv\`, `//srv//share`, `///srv/share`, `//srv/../x` | InvalidPath for missing, empty or ambiguous root components. |
| P13 | W `\\?\C:\x`, `\\.\pipe\x`, `//?/UNC/srv/share` | Unsupported before normalizing dots or separators. |
| P14 | W `1:abc`, `C:dir:x`, `dir/name:stream` | InvalidPath. Each is ordinary POSIX text. |
| P15 | Either flavor, embedded U+0000 before a separator or inside a suffix | InvalidPath from every operation, including Kind. |

## Join and inspect

| ID | Call | Required result |
|---|---|---|
| P16 | P Join `/srv/app` and `settings.toml` | `/srv/app/settings.toml`. |
| P17 | P Join `/srv/app` and `../outside` | `/srv/outside`. Explicit demonstration that Join does not enforce confinement. |
| P18 | P Join empty and `a//b`, then `a//b` and empty | Both yield `a/b`. Two empty inputs yield ".". |
| P19 | P Join `/srv` with `/etc` or `//host` | AnchoredChild. Never discard the base silently. |
| P20 | W Join `C:\base` with `C:x`, `D:\x`, `\x` or `//srv/share/x` | AnchoredChild for each, including the same drive. |
| P21 | W Join `C:` and `build`, then `C:\` and `build` | `C:build` and `C:\build`. |
| P22 | W Join `//srv/share/dir` and `../../out` | `\\srv\share\out`. |
| P23 | Base and Dir on P `/`, P `//`, W `C:\`, W `\\srv\share` and W `C:` | Empty base, Dir equal to each cleaned root or drive spelling. |
| P24 | P `a/b/../c/` and `a/b/..` | Base c and a. Dir a and ".". Inspect after cleaning. |
| P25 | P `..`, `../..`, `../x` | Dir ".", "..", ".." respectively. |
| P26 | W `C:report.txt` and `C:\report.txt` | Same Base report.txt. Dir `C:.` and `C:\` respectively. |
| P27 | P `.env`, `..env`, `name.`, `...`, `dir.old/file` | Empty Extension throughout. |
| P28 | Either flavor, `.env.local`, `a..b`, `archive.tar.gz`, `café.OB` | ".local", ".b", ".gz", ".OB". |
| P29 | P `a/ é /🙂.txt` and a decomposed equivalent of é | Spaces, emoji and original normalization form survive. Distinct scalar spellings stay distinct. |

## Relative paths and properties

| ID | Call | Required result |
|---|---|---|
| P30 | P Relative `/docs/api` to `/docs/img/logo.svg` | `../img/logo.svg`. |
| P31 | P Relative `/a/b` to `/a/b/.`, `/a`, `/`, `/a/b/c` | ".", "..", "../.." and "c". |
| P32 | P Relative `/a/b` to `/a/beta` | `../beta`. Compare complete components. |
| P33 | W Relative `C:\App\src` to `C:/App/lib/a.ob` | `..\lib\a.ob`. |
| P34 | W Relative `//srv/share/a` to `//srv/share/b` | `..\b`. Changing server or share gives DifferentRoot. |
| P35 | W `C:\a` to `D:\a` or `c:\a`, P `/` to `//` | DifferentRoot. No assumed case equivalence. |
| P36 | W Relative with `C:x` or `\x`, P with empty or relative input on either side | NotQualified. Never consult host defaults. |
| P37 | Unknown flavor with invalid input, then malformed base with anchored child | InvalidFlavor first. With valid flavor, reject malformed base before the child constraint. |
| P38 | Generate valid paths for each kind with repeated separators, dots, parents and Unicode | Clean twice equals Clean once. Kind survives cleaning. Join(Dir, Base) reproduces Clean. |
| P39 | Generate pairs on each qualified anchor | Every successful Relative yields a Plain result. Joining it to the origin gives the cleaned target. |
| P40 | Reduced representable length and deeply nested inputs | TooLarge preserves output. Measure work and peak temporary space on 1,000, 10,000 and 100,000 components. No repeated prefix rescans. |
| P41 | Repeat on hosts with different working directories, drive state and locales. Trace host operations. | Same lexical outputs. No filesystem queries. Do not claim link safety or host validity. |

Run cross-host fixtures including Windows spellings on POSIX and vice versa. Record compiler revision,
target and evidence stage. Keep filesystem resolution tests with [IO.Files](IO-FILES-TESTS.md).

### Native replay · 17 December 2026

Run `bosun path` at the repository root (arguments as in the [README](../../README.md#running-the-tests)).
On Linux x86-64 compiler SHA-256
`0bcd12e28557f4524951933eddec6cd7cb55c292ac9ceaff2f76b30b52b397f4`
passed P01–P40. The client checked 2,072 generated paths and 5,184 ordered
pairs across four qualified anchors. A disposable build limited output to
four scalars to test exact fit, cancellation and rollback.

| Components in Clean | Process elapsed | Peak charged heap bytes | Allocations |
|---:|---:|---:|---:|
| 1,000 | 4 ms | 261,360 | 12,074 |
| 10,000 | 21 ms | 2,475,728 | 120,090 |
| 100,000 | 252 ms | 23,801,680 | 1,200,108 |

Each row is one native process including input construction, startup and
assertions. All reported zero live records. These are observations, not
performance thresholds.

P41 is partial. Two working directories with C and C.UTF-8 passed the same
POSIX and Windows cases. Adding `--trace /tmp/path.trace` on Linux recorded
only executable startup and dynamic loader accesses, with no working
directory query or path lookup by the library. A Windows host and differing
drive states remain untested.

### Design check · 17 December 2026

A reference model checked 2,072 paths across eight flavor and anchor combinations. It
enumerated sequences of zero through three components drawn from dot, parent, a, b, é and 🙂.
Cleaning was idempotent, anchors survived and rejoining directory and base reproduced the cleaned
spelling. All 28,900 ordered pairs of distinct or equal cleaned paths within four qualified anchor
fixtures passed the Relative and Join round trip. This checks consistency of the proposed rules.
It does not establish native compiler behavior, host acceptance or filesystem identity.

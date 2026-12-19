# Running the stdlib tests

You don't need any of this to use the library. It is for checking a change
to the library itself.

## What you need

All of these run on Linux x86-64 (glibc 2.31 or later):

| Tool | Version | What it is for | How to get it |
|---|---|---|---|
| Gritpack | 1.2.90 or later | resolves the stdlib and the test clients | [gritpack.org](https://gritpack.org) |
| Bosun | 1.0.0 | runs the tasks in [bosun.capt](../bosun.capt) | `gritpack install bosun 1.0.0` |
| Captain | 1.0.0 | runs each suite's `tests/<suite>/check.capt` | `gritpack install captain 1.0.0` |
| Captain std | the same build as Captain | the Captain modules the suites import: `Std::FileTree`, `Std::TextUtilities`, `Std::TextLists`, `Std::JsonEncoding`, `Std::Utc` | see below |
| Oberon compiler | 1.0.0 | builds and runs the native test clients | the Oberon 1.0.0 release |
| rustc | any stable | the `files` and `transfer` suites build a small reference client | [rustup.rs](https://rustup.rs) |
| cc | clang 18 | the `directories` suite links a small C helper | your distribution's `clang-18` package |

**Captain std.** The suites need Captain's `lib/std` folder from the same
build as your Captain. Pass it as `std=`. It is not part of the Gritpack
package.

**Compilers.** Each suite builds its clients twice: once with the `debug=`
compiler and once with the `release=` compiler. If you only have the released
`oberon`, pass it for both.

## Running them

Run these from the root of this repository. Use absolute paths. `scratch=`
must be an empty directory you can write to.

```sh
bosun check std=$CAPTAIN_STD
```

`check` compiles every suite and runs the fixture models. It needs no
compiler.

```sh
bosun text std=$CAPTAIN_STD debug=$OBERON release=$OBERON \
  gritpack=$(command -v gritpack) scratch=$PWD/.scratch
```

That runs one suite. `bosun list` names them all.

```sh
bosun test std=$CAPTAIN_STD debug=$OBERON release=$OBERON \
  gritpack=$(command -v gritpack) rustc=$(command -v rustc) cc=$(command -v clang-18) \
  scratch=$PWD/.scratch
```

That runs every suite.

## Reading the result

| Exit | Means |
|---|---|
| 0 | every step passed |
| 1 | a step failed |
| 2 | a step could not be judged, for example because something it needs was not provided |
| 128 + signal | the run was cancelled |

Only 0 is a pass. Each run leaves its logs and a report under `.bosun/`.

`check` also confirms that the package version and every test pin agree.

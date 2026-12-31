# Running the stdlib tests

You don't need any of this to use the library. It is for checking a change
to the library itself.

## Unit tests of files and directories

`IO.Files`, `IO.Directories` and `IO.FileTransfer` are tested by Oberon alone,
run on macOS and Linux:

```sh
test/run.sh                    # every part, about three minutes
test/run.sh disk               # one part
test/run.sh -O memory          # with options for oberon
test/run.sh --filter TestCopy  # only the unit tests with this in their name; it fails if no test has it
test/run.sh --list             # the names of the parts
```

It needs the `oberon` compiler with its Gritpack and a POSIX shell, and Captain
0.6.0 or later for the last three parts. Exit status 0 means that all tests
passed. What cannot run on your computer is named at the end and has not passed.
A part takes about a minute or less, `each` somewhat more.

| Part | What it does |
|---|---|
| `memory` | `test/memory/Host`: `Host.Files` and `Host.Directories` in Oberon, over a tree in memory. A test tells them to move few bytes, to run out of space, to fail or to break their contract, and counts the calls. It also shows that `ReadAll` allocates as often when the host moves few bytes at once. |
| `statuses` | the same tests, while the statuses in `IO` have other numbers. A number of the host that the library passes on as its own fails here. |
| `script` | `test/script/Host`: a `Host.Directories` that gives fixed answers |
| `each` | the tests of `memory` and `script` again, each in a process of its own |
| `disk` | the real file system: the tests that hold on any host, and two processes that replace a file while a third reads it |
| `bytes` | the tests of `disk` on files that Captain made. Afterwards Captain compares every byte that the library wrote. |
| `publication` | Captain watches from outside how the library replaces a file: the offsets of its descriptors, a directory that moves away, a foreign file in the place of the unfinished one, and a second device |
| `transfer` | Captain makes the vectors of [IO-TRANSFER-TESTS](specs/IO-TRANSFER-TESTS.md) and builds a client from them |

A module in Oberon can have several parts. `src/IO/Files.ob` is the library,
and `test/IO/Files.ob` is a second part of the same module `IO.Files`: it sees
the private names, so it can check them without exporting any. Tests are
exported procedures `Test...` in a module whose name ends in `Test`, and
`oberon test`, in the part `each`, runs each in a process of its own.

Parts belong together only inside one package, and the published package holds
`src` alone. So `run.sh` copies `src` and the parts of `test` into a temporary
package, runs the tests there and removes it.

The rest of this page is about the other suites, which Bosun runs. `bosun unit`
runs all of the above, and most of it again with `-O`.

## What you need

The suites run on Linux x86-64 (glibc 2.31 or later) and, except for two that
are named below, on macOS:

| Tool | Version | What it is for |
|---|---|---|
| Gritpack | 1.2.90 or later | installs the tools below, and resolves the stdlib and the test clients |
| Bosun | 1.0.1 or later, last run with 1.1.0 | runs the tasks in [bosun.capt](../bosun.capt) |
| Captain | 1.0.1 or later, last run with 1.1.0 | runs each suite's `tests/<suite>/check.capt` |
| Oberon compiler | 1.2.0 or later, last run with 1.2.0 and 1.4.0 | builds and runs the native test clients |

Captain has its `Std` modules built in, so there is nothing else to
fetch. Captain and Bosun 1.0.0 can't run these tests.

## Installing the tools

Get Gritpack from [gritpack.org](https://gritpack.org). Then install Captain
and Bosun from its public hub:

```sh
gritpack license show captain@1.1.0
gritpack license show bosun@1.1.0
gritpack install captain 1.1.0 --accept-license
gritpack install bosun 1.1.0 --accept-license
```

Both packages need their licence accepted once. The first two commands show
it; `--accept-license` accepts it.

Gritpack puts `captain` and `bosun` in its `bin` directory. That directory,
and `gritpack` itself, must be on your `PATH`: Bosun starts `captain` by
name, and the compiler starts `gritpack` by name.

Install the Oberon compiler, 1.2.0 or later, from its release.

## Running them

Run these from the root of this repository. Give every tool as an absolute
path to the file itself, not to a symbolic link: the suites refuse links.
`scratch=` must be an empty directory you can write to.

```sh
bosun check
```

`check` compiles every suite and runs the fixture models. It needs no
compiler.

```sh
OBERON=$(readlink -f "$(command -v oberon)")
GRITPACK=$(readlink -f "$(command -v gritpack)")
bosun text debug=$OBERON release=$OBERON gritpack=$GRITPACK scratch=$PWD/.scratch
```

That runs one suite. `bosun list` names them all.

```sh
bosun test debug=$OBERON release=$OBERON gritpack=$GRITPACK scratch=$PWD/.scratch
```

That runs every suite.

**Compilers.** Each suite builds its clients twice: once with the `debug=`
compiler and once with the `release=` compiler. If you only have the released
`oberon`, pass it for both.

**macOS.** Two entries hold only on Linux and fail on macOS:

| Suite | Why |
|---|---|
| `process` | the check reads the child processes from `/proc`. Its model runs with `bosun check`. |
| `console`, entry `provided` | it writes to `/dev/full`. The entry `native` passes. |

With Oberon 1.2.0 `parse` and one of 16 builds of `hostFree` fail there too: that
program, built with `-O`, does not
link (`_memset_pattern16` is undefined). That is the compiler: 1.4.0 passes.

`bosun test` runs all of these, so on macOS it ends with 1. Name the other
suites instead. `relay`, `ip`, `buffered`, `tcp` and `udp` have not been tried on
macOS yet.

**Sockets.** `tcp`, `udp` and `networkStatuses` open sockets, on the loopback
address only. No other suite does.

## Reading the result

| Exit | Means |
|---|---|
| 0 | every step passed |
| 1 | a step failed |
| 2 | a step could not be judged, for example because something it needs was not provided |
| 128 + signal | the run was cancelled |

Only 0 is a pass. Each run leaves its logs and a report under `.bosun/`.

`check` also confirms that the package version and every test pin agree.

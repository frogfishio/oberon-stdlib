# Running the stdlib tests

You don't need any of this to use the library. It is for checking a change
to the library itself.

## What you need

All of these run on Linux x86-64 (glibc 2.31 or later):

| Tool | Version | What it is for |
|---|---|---|
| Gritpack | 1.2.90 or later | installs the tools below, and resolves the stdlib and the test clients |
| Bosun | 1.0.1 or later | runs the tasks in [bosun.capt](../bosun.capt) |
| Captain | 1.0.1 or later | runs each suite's `tests/<suite>/check.capt` |
| Oberon compiler | 1.0.0 | builds and runs the native test clients |
| rustc | any stable | the `files` and `transfer` suites build a small reference client |
| cc | clang 18 | the `directories` suite links a small C helper |

Captain 1.0.1 has its `Std` modules built in, so there is nothing else to
fetch. Captain and Bosun 1.0.0 can't run these tests.

## Installing the tools

Get Gritpack from [gritpack.org](https://gritpack.org). Then install Captain
and Bosun from its public hub:

```sh
gritpack license show captain@1.0.1
gritpack license show bosun@1.0.1
gritpack install captain 1.0.1 --accept-license
gritpack install bosun 1.0.1 --accept-license
```

Both packages need their licence accepted once. The first two commands show
it; `--accept-license` accepts it.

Gritpack puts `captain` and `bosun` in its `bin` directory. That directory,
and `gritpack` itself, must be on your `PATH`: Bosun starts `captain` by
name, and the compiler starts `gritpack` by name.

Install the Oberon compiler from the Oberon 1.0.0 release, `rustc` from
[rustup.rs](https://rustup.rs), and `clang-18` from your distribution.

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
bosun test debug=$OBERON release=$OBERON gritpack=$GRITPACK \
  rustc=$(readlink -f "$(command -v rustc)") cc=$(readlink -f "$(command -v clang-18)") \
  scratch=$PWD/.scratch
```

That runs every suite.

**Compilers.** Each suite builds its clients twice: once with the `debug=`
compiler and once with the `release=` compiler. If you only have the released
`oberon`, pass it for both.

## Reading the result

| Exit | Means |
|---|---|
| 0 | every step passed |
| 1 | a step failed |
| 2 | a step could not be judged, for example because something it needs was not provided |
| 128 + signal | the run was cancelled |

Only 0 is a pass. Each run leaves its logs and a report under `.bosun/`.

`check` also confirms that the package version and every test pin agree.

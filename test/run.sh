#!/bin/sh
# Runs the tests of files, directories and transfers with the installed Oberon.
#
# Needs Oberon 1.2.0 or later with its gritpack, and a POSIX shell. The last three
# parts need Captain too, 0.6.0 or later. It runs on macOS and Linux as an
# ordinary user, never as root: root may read and write what a test closes.
#
#   test/run.sh                    every part, one after the other
#   test/run.sh disk               one part; several names run several
#   test/run.sh -O memory          with options for oberon: -O, --heap native
#   test/run.sh --filter TestCopy  only the unit tests with this in their name; it fails if no test has it
#   test/run.sh --list             the names of the parts
#
# Each part takes less than a minute, `each` one to two, and leaves nothing
# behind.
#
#   memory    test/memory/Host replaces Host.Files and Host.Directories by a file
#             system in memory that fails when a test asks for it. It also counts that
#             ReadAll allocates as often when the host moves few bytes at once
#   statuses  the same, while the statuses in IO have other numbers: a number of
#             the host that the library passes on as its own fails here
#   script    test/script/Host replaces Host.Directories by fixed answers
#   each      the tests of memory and script again, each in a process of its own
#   disk      the tests that hold on any host, on the real file system, and two
#             processes that replace a file while a third one reads it
#   bytes     the same tests on files that Captain made; afterwards Captain
#             compares every byte that the library wrote
#   publication  Captain watches how a file is replaced: descriptors, moved
#             directories, foreign files and a second device
#   transfer  Captain makes the vectors for IO.Transfer from its specification
#
# What cannot run here says so on a line that starts with "--", and the last lines
# repeat it: such a check has not passed. Exit status 0: all that ran has passed.
# 1: something failed. 2: no such part. 3: nothing failed, but a whole part did
# not run, because there is no Captain.
#
# publication needs a second device for a copy and a rename: /dev/shm on Linux, and
# on macOS a small disk image that it makes and removes. Without one the rest of it
# runs. A name that is not UTF-8 is impossible on most file systems of macOS. And
# on macOS a program made with a compiler before 1.3.0 waits in the open of a named
# pipe, so there run.sh holds the pipe open for it.
#
# A module in src and its part in test are one module only inside one package,
# and the published package holds src alone. So each run copies both into a
# package of its own in a temporary directory, and removes it afterwards.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
parts="memory statuses script each disk bytes publication transfer"
options= hosts= filter=
while [ $# -gt 0 ]; do
  case $1 in
    memory|statuses|script|each|disk|bytes|publication|transfer) hosts="$hosts $1" ;;
    --list) echo "$parts" | tr ' ' '\n'; exit 0 ;;
    --filter) filter=$2; shift ;;
    --heap) options="$options $1 $2"; shift ;;
    -*) options="$options $1" ;;
    *) echo "test/run.sh: no part is called $1; there are $parts" >&2; exit 2 ;;
  esac
  shift
done
[ -z "$filter" ] || hosts=" each"
[ -n "$hosts" ] || hosts=$parts
[ "$(id -u)" != 0 ] || { echo "test/run.sh: not as root: root may write what a test closes" >&2; exit 2; }
work=$(cd "${TMPDIR:-/tmp}" && mktemp -d "$PWD/oberon-unit.XXXXXX")
other=
finish() {
  if [ -s "$work/look/io/pid" ]; then kill "$(cat "$work/look/io/pid")" 2>/dev/null || :; fi
  case $other in "") ;; "$work"/*) hdiutil detach -quiet "$other" || : ;; *) rm -rf "$other" ;; esac
  other=
  chmod -R u+w "$work"; rm -rf "$work"
}
trap finish EXIT
trap 'exit 1' HUP INT TERM

fail() { echo "test/run.sh: $*" >&2; exit 1; }

# Something that cannot run here. It counts as not run.
missed=
miss() { echo "--  $1"; missed="$missed--  $1
"; }
whole=0

# Only for a compiler that needs it: elsewhere a program that waits in the open of
# a named pipe is a failure, and must not be hidden.
held=no
case $(uname -s),$(oberon --version) in Darwin,"oberon 1."[0-2].*) held=yes ;; esac
holding() { if [ $held = yes ]; then "$@" 9<>pipe; else "$@"; fi; }

# Ok stays 0. The others go from 991 on.
renumber() {
  sed -e 's/^\( *[A-Z][A-Za-z]*\* = \)\([1-9][0-9]*\);/\199\2;/' "$1" > "$1.new"
  cmp -s "$1" "$1.new" && fail "no status got another number"
  mv "$1.new" "$1"
}

# package HOST: the library, the parts and tests of test/, and the host.
package() {
  p=$work/$1
  mkdir -p "$p/tests" "$p/host"
  cp -R "$root/src" "$p/src"
  cp -R "$root/test/IO" "$p/tests/IO"
  case $1 in
    statuses) cp -R "$root/test/memory/." "$p/host"; renumber "$p/src/IO.ob" ;;
    *) cp -R "$root/test/$1/." "$p/host" ;;
  esac
  if [ "$1" = script ]; then
    rm -r "$p/tests/IO/Files.ob" "$p/tests/IO/FilesTest" "$p/tests/IO/FileTransferTest" \
      "$p/tests/IO/Replay.ob" "$p/tests/IO/Fixtures.ob" "$p/tests/IO/DirectoriesTest/Native.ob"
  else
    cp "$root/tests/transfer/src/Frame.ob" "$p/tests/Frame.ob"
    # The same loop again, on lines in memory.
    sed -e 's/Replay\([;.]\)/MemoryReplay\1/' -e 's/IO\.Files\.Lines/IO.Memory.Lines/' \
      "$root/test/IO/Replay.ob" > "$p/tests/MemoryReplay.ob"
  fi
  manifest "$1"
}

manifest() {
  cat > "$p/gritpack.toml" <<END
[package]
name = "@oberon/stdlib-unit-$1"
version = "0.0.0"
dialect = "oberon/07z"
encoding = "source/utf8"
files = ["src/**", "tests/**", "host/**"]
END
}

# Every record is freed at the end.
clean() { grep -q 'live_records=0' "$1" || { cat "$1" >&2; fail "records are left"; }; }

special_files() {
  mkfifo pipe; ln -s abc link; ln -s abc copy-link
  mkdir ops ops/sealed; printf s > ops/sealed/file; chmod 500 ops/sealed
  ln -s keep ops/link; ln -s keep ops/hop; ln -s keep ops/over; ln -s nowhere ops/dangling
}

special_directories() {
  mkfifo pipe; ln -s empty hollow
  mkdir tree tree/src; ln -s .. tree/src/back; ln -s missing tree/broken
}

disk() {
  program=$work/disk/program
  # shellcheck disable=SC2086
  oberon build $options --heap-stats -o "$program" "$work/disk"
  mkdir "$work/files" "$work/directories" "$work/race"
  cd "$work/files"; special_files
  holding "$program" files 2> "$work/log" || { cat "$work/log" >&2; fail "files on disk"; }
  clean "$work/log"
  [ "$(readlink ops/hopped)" = keep ] || fail "ops/hopped is not the link that moved"
  [ -z "$(find . -name '.ob-stage*' -o -name '.oberon*')" ] || fail "an unfinished file is left"
  open=$(find out-* staged busy ops/durable ops/cut copied -type f \( -perm -040 -o -perm -020 -o -perm -004 -o -perm -002 \))
  [ -z "$open" ] || fail "readable by others: $open"
  echo "ok  disk files"
  cd "$work/directories"; special_directories
  holding "$program" directories 2> "$work/log" || { cat "$work/log" >&2; fail "directories on disk"; }
  clean "$work/log"
  [ "$(readlink tree/src/back)" = .. ] || fail "tree/src/back changed"
  echo "ok  disk directories"
  mkdir bad
  # In a shell of its own: dash ends where a redirection of : fails.
  if ( : > "bad/$(printf 'bad\377')" ) 2>/dev/null; then
    "$program" unreadable 2> "$work/log" || { cat "$work/log" >&2; fail "a name that is not UTF-8"; }
    echo "ok  disk unreadable name"
  else miss "disk, a name that is not UTF-8: this file system refuses such a name"
  fi
  cd "$work/race"
  head -c 4096 /dev/zero | tr '\0' x > target
  "$program" reader 2> "$work/log" & reader=$!
  "$program" a 2> "$work/log.a" & a=$!
  "$program" b 2> "$work/log.b" & b=$!
  one=0; wait $a || one=$?
  two=0; wait $b || two=$?
  : > done
  three=0; wait $reader || three=$?
  case $one,$two,$three in
    41,42,0|42,41,0) ;;
    *) cat "$work/log" "$work/log.a" "$work/log.b" >&2; fail "the race ended with $one, $two and $three" ;;
  esac
  clean "$work/log"; clean "$work/log.a"; clean "$work/log.b"
  [ "$(ls -A | sort | tr '\n' ' ')" = "done exclusive target " ] || fail "the race left $(ls -A)"
  echo "ok  disk race"
  cd "$root"
}

# Captain 1 starts programs only with a permission that 0.6.0 does not know.
may=
if command -v captain >/dev/null; then
  case $(captain --help 2>&1) in *--allow-exec*) may=--allow-exec ;; esac
fi

# captain CHECK ENTRY ARGUMENTS: run an entry of tests/CHECK/check.capt. It
# has passed only if it says so.
check() {
  suite=$1 entry=$2; shift 2
  [ -f "$work/$suite.capb" ] ||
    captain build "$root/tests/$suite/check.capt" -I "$root/tests/plain" -o "$work/$suite.capb" >"$work/log" 2>&1 || { cat "$work/log" >&2; fail "tests/$suite/check.capt"; }
  captain run "$work/$suite.capb" "$entry" "$@" $may --allow-write "$work" --log "$work/captain.log" >"$work/log" 2>&1 || { cat "$work/log" >&2; fail "$suite, $entry"; }
  said=$(sed -n 's/^"passed: \(.*\)"$/\1/p' "$work/log")
  [ -n "$said" ] || { cat "$work/log" >&2; fail "$suite, $entry"; }
  echo "ok  $suite, $entry: ${said%% NOT RUN: *}"
  case $said in *" NOT RUN: "*) miss "$suite, $entry: ${said#* NOT RUN: }" ;; esac
}

bytes() {
  # shellcheck disable=SC2086
  oberon build $options --heap-stats --quiet -o "$work/program" "$work/disk"
  mkdir "$work/look"
  check files bytes program="$work/program" work="$work/look" held=$held
}

# image ARGUMENTS: hdiutil, for a minute at most. It has been seen to wait forever
# for a new disk, and then nothing of the library was tested.
image() {
  hdiutil "$@" & job=$! i=0
  while kill -0 $job 2>/dev/null; do
    i=$((i+1))
    [ $i -le 300 ] || { pkill -P $job || :; kill $job 2>/dev/null || :; fail "no second device: hdiutil $1 does not end"; }
    sleep 0.2
  done
  wait $job || fail "no second device: hdiutil $1"
}

publication() {
  p=$work/publication
  mkdir -p "$p/tests" "$work/look"
  cp -R "$root/src" "$p/src"; cp "$root/tests/files/src/Main.ob" "$p/tests/Main.ob"
  manifest publication
  # shellcheck disable=SC2086
  oberon build $options --heap-stats --quiet -o "$work/program" "$p"
  if [ -d /dev/shm ] && [ -w /dev/shm ]; then other=$(mktemp -d /dev/shm/oberon-unit.XXXXXX)
  elif command -v hdiutil >/dev/null; then
    image create -quiet -size 8m -fs HFS+ -volname oberon-unit "$work/image"
    mkdir "$work/other"
    image attach -quiet -nobrowse -mountpoint "$work/other" "$work/image.dmg"
    other=$work/other
  else mkdir "$work/none"
  fi
  check files publication program="$work/program" work="$work/look" other="${other:-$work/none}"
  case $other in "") ;; "$work"/*) hdiutil detach -quiet "$other" ;; *) rm -rf "$other" ;; esac
  other=
}

# single: how often IO.Files.ReadAll allocates follows from the size of the file, and
# not from how much the host moves at once. The same file, read in several ways.
single() {
  # shellcheck disable=SC2086
  oberon build $options --heap-stats --quiet -o "$work/program" "$work/memory"
  first=
  for most in 512 100 3 1; do
    "$work/program" $most 2> "$work/log" || { cat "$work/log" >&2; fail "ReadAll, $most bytes at once"; }
    clean "$work/log"
    count=$(sed -n 's/.* allocations=\([1-9][0-9]*\) .*/\1/p' "$work/log")
    [ -n "$count" ] || { cat "$work/log" >&2; fail "ReadAll: no allocation was counted"; }
    [ "${first:=$count}" = "$count" ] || fail "ReadAll allocates more or less often when the host moves $most bytes at once"
  done
  echo "ok  ReadAll allocates as often, however little the host moves at once"
}

# one HOST: all its tests in one process, which must free every record.
one() {
  # shellcheck disable=SC2086
  oberon run $options --heap-stats "$work/$1" 2> "$work/log" || { cat "$work/log" >&2; fail "$1"; }
  clean "$work/log"
  echo "ok  $1, and no record left"
}

for host in $hosts; do
  echo "== $host$options"
  case $host in bytes|publication|transfer)
    command -v captain >/dev/null || { miss "$host: there is no captain on PATH"; whole=3; continue; } ;;
  esac
  case $host in
    memory) package memory; one memory; single ;;
    statuses|script) package "$host"; one "$host" ;;
    each)
      found=no
      for h in memory script; do
        package "$h"
        # shellcheck disable=SC2086
        if [ -z "$filter" ]; then oberon test $options "$work/$h"
        elif oberon test --list --filter "$filter" "$work/$h" 2>/dev/null | grep -q .; then found=yes; oberon test $options --filter "$filter" "$work/$h"
        else echo "--  no such test in $h"
        fi
      done
      [ -z "$filter" ] || [ $found = yes ] || fail "no test has $filter in its name" ;;
    disk) package disk; disk ;;
    bytes) package disk; bytes ;;
    publication) publication ;;
    transfer) check transfer native stdlib="$root" scratch="$work" gritpack="$(command -v gritpack)" compiler="$(command -v oberon)" ;;
  esac
  chmod -R u+w "$work"; rm -rf "${work:?}"/*
done
[ -z "$missed" ] || printf '== not run here\n%s' "$missed"
exit $whole

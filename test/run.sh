#!/bin/sh
# Runs the unit tests of test/ with the installed Oberon.
#
#   test/run.sh            all four hosts, unoptimized
#   test/run.sh -O memory  one host, with options for oberon
#
#   memory  test/memory/Host replaces Host.Files and Host.Directories by a file
#           system in memory that fails when a test asks for it
#   statuses  the same, while the statuses in IO have other numbers: a number of the
#           host that the library passes on as its own fails here
#   script  test/script/Host replaces Host.Directories by fixed answers
#   disk    the tests that hold on any host, on the real file system
#
# A module in src and its part in test are one module only inside one package,
# and the published package holds src alone. So each run copies both into a
# package of its own in a temporary directory, and removes it afterwards.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
options= hosts=
while [ $# -gt 0 ]; do
  case $1 in
    memory|statuses|script|disk) hosts="$hosts $1" ;;
    --heap) options="$options $1 $2"; shift ;;
    *) options="$options $1" ;;
  esac
  shift
done
[ -n "$hosts" ] || hosts="memory statuses script disk"
work=$(mktemp -d "${TMPDIR:-/tmp}/oberon-unit.XXXXXX")
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM

fail() { echo "test/run.sh: $*" >&2; exit 1; }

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
  "$program" files 2> "$work/log" || { cat "$work/log" >&2; fail "files on disk"; }
  clean "$work/log"
  [ "$(readlink ops/hopped)" = keep ] || fail "ops/hopped is not the link that moved"
  [ -z "$(find . -name '.ob-stage*' -o -name '.oberon*')" ] || fail "an unfinished file is left"
  open=$(find out-* staged busy ops/durable ops/cut copied -type f \( -perm -040 -o -perm -020 -o -perm -004 -o -perm -002 \))
  [ -z "$open" ] || fail "readable by others: $open"
  echo "ok  disk files"
  cd "$work/directories"; special_directories
  "$program" directories 2> "$work/log" || { cat "$work/log" >&2; fail "directories on disk"; }
  clean "$work/log"
  [ "$(readlink tree/src/back)" = .. ] || fail "tree/src/back changed"
  echo "ok  disk directories"
  mkdir bad
  if : 2>/dev/null > "bad/$(printf 'bad\377')"; then
    "$program" unreadable 2> "$work/log" || { cat "$work/log" >&2; fail "a name that is not UTF-8"; }
    echo "ok  disk unreadable name"
  else echo "--  disk unreadable name: this file system refuses such a name"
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

for host in $hosts; do
  echo "== $host$options"
  package "$host"
  if [ "$host" = disk ]; then disk
  else
    # shellcheck disable=SC2086
    oberon test $options "$work/$host"
    # shellcheck disable=SC2086
    oberon run $options --heap-stats "$work/$host" 2> "$work/log" || { cat "$work/log" >&2; fail "$host in one process"; }
    clean "$work/log"
    echo "ok  $host in one process, no record left"
  fi
  chmod -R u+w "$work"; rm -rf "${work:?}"/*
done

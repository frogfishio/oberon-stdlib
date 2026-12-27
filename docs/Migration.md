# Migrating to the Oberon standard library 1.x

Use this guide to upgrade from 0.1.0 or a 1.0 release candidate. See the
[public signatures](Signatures.md) for the API.

For an existing project, set the dependency in `gritpack.toml` under
`[dependencies]` to `"@oberon/stdlib" = "^1.1.0"`. Run `gritpack sync` and
`gritpack verify`, then commit the updated manifest and lock together.

## From 1.0.0

Nothing was removed or renamed, and nothing does anything else than before. If
the lock stays at 1.0.0, one of your libraries asks for exactly that version.
Take its next release.

## From 0.1.0

Nothing that 0.1.0 exported was removed, renamed or renumbered. Its 29 public
procedures keep their headers, and code written against 0.1.0 compiles
unchanged. 1.0.0 adds the modules and procedures listed in the
[module table](../README.md#modules).

An existing lock on 0.1.0 keeps restoring 0.1.0. To move, change the
dependency deliberately, sync, and review the lock change. Never edit files
under `packages/`.

What does change is the toolchain around the library:

- **The compiler provides SYSTEM and Host.** A client depends on the stdlib
  package alone. Remove any `oberon-host` (or other platform package)
  dependency from `gritpack.toml`, and delete any local `SYSTEM.ob` or Host
  marker modules: a visible source module with the same name hides the
  compiler's own.
- **Gritpack 1.2.90 or later.** Every program that shares a Gritpack state
  directory must be 1.2.90 or later.
- **Rebuild together.** Rebuild libraries and clients with the same compiler,
  so that every archive has the same archive revision.

## From RC4

Update the dependency and lock as above. The Oberon module sources are unchanged from RC4.

## From RC1 through RC3

- **IO.Lines.NextText moved to IO.Lines.Text.** Import `LT := IO.Lines.Text`
  and change `L.NextText(...)` to `LT.NextText(...)`. The argument list is
  unchanged. Keep `L := IO.Lines` for the scanner, lines and statuses.
- **New file operations.** IO.Files adds Size, Seek, Truncate, Sync, Remove,
  Rename and FinishDurable, and IO.Directories adds Remove. They come with two
  new statuses: `IO.Files.CrossDevice` (16), returned by Rename across
  filesystems, and `IO.Directories.NotEmpty` (17), returned by Remove of a
  directory that still has entries. A `CASE` over these statuses with no ELSE
  branch must cover the new values.
- **Process.Children** is new. It starts and supervises child programs over
  the compiler's Host.Children binding. See the
  [child process guide](Platform.md#processchildren).

## Language changes that affect library callers

These come from the Oberon 1.0.0 language definition, not from the library,
but they change how callers handle allocation:

- An explicit `NEW` that cannot get storage assigns NIL instead of trapping.
  Check the pointer after `NEW` wherever storage can run out, for example
  under a `--heap-size` budget. Implicit storage exhaustion still traps.
- `FREE` of a NIL pointer does nothing.

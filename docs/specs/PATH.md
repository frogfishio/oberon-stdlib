# Path · lexical operations on STRING paths

17 December 2026 · Implemented in Oberon · [Acceptance cases](PATH-TESTS.md) · [IO.Files](IO-FILES.md)

Choose Path.POSIX or Path.Windows explicitly. The same call produces the same text on every host.
Use Path for spelling and component arithmetic. Only a filesystem can resolve links, check access
or establish whether two names refer to one object. Path never opens a file or consults a working
directory, drive state, locale or environment variable.

## Start with the caller

### Locate a sibling configuration file

```oberon
status := Path.Dir(Path.POSIX, "/srv/app/main.ob", folder);
IF status = Path.Ok THEN
  status := Path.Join(Path.POSIX, folder, "settings.toml", config)
END;
IF status = Path.Ok THEN
  loaded := Files.ReadAll(config, 65536, document, report)
ELSE
  ReportPath(status)
END
```

The result is "/srv/app/settings.toml". Files aliases IO.Files. Use the flavor appropriate to
the destination host before opening anything. Files.ReadAll keeps its separate IO result.
Do not clean an untrusted name to authorize access. A child containing .. may leave the base.

### Inspect a Windows path on another host

```oberon
status := Path.Extension(Path.Windows, "C:\build\archive.tar.gz"::raw, suffix);
IF status = Path.Ok THEN Show(suffix) END
```

The result is ".gz". The raw tag preserves the backslashes at compile time. The argument is an
ordinary STRING. Windows syntax can be inspected on a POSIX host without translating file names.

### Produce a relative link

```oberon
status := Path.Relative(Path.POSIX, "/docs/api", "/docs/img/logo.svg", link);
IF status = Path.Ok THEN
  UseLink(link)
ELSE
  ReportPath(status)
END
```

The result is "../img/logo.svg". The first path is a directory by contract. For a document path
take Dir first. A different root or insufficient drive context produces a named failure.

## Public interface

```oberon
PROCEDURE Kind*(flavor: INTEGER; path: STRING; VAR kind: INTEGER): INTEGER;
PROCEDURE Clean*(flavor: INTEGER; path: STRING; VAR result: STRING): INTEGER;
PROCEDURE Join*(flavor: INTEGER; base, child: STRING; VAR result: STRING): INTEGER;
PROCEDURE Base*(flavor: INTEGER; path: STRING; VAR result: STRING): INTEGER;
PROCEDURE Dir*(flavor: INTEGER; path: STRING; VAR result: STRING): INTEGER;
PROCEDURE Extension*(flavor: INTEGER; path: STRING; VAR result: STRING): INTEGER;
PROCEDURE Relative*(flavor: INTEGER; fromDir, target: STRING; VAR result: STRING): INTEGER;
```

Use the same argument order throughout. Return Ok = 0 on success. Every failure preserves the
previous output. An empty successful result is meaningful. Keep input and output variables
distinct. No overloads, implicit host selection or stored views. Kind classifies the entire
input after validating its grammar. The table below identifies the four fully qualified root kinds.

## Recognizing roots

Examples below show path contents, with backslashes taken literally.

| Flavor | Kind | Example | Canonical anchor | Fully qualified |
|---|---|---|---|---|
| Either | Plain | `logs` or empty | empty | No |
| POSIX | PosixRoot | `/logs` | `/` | Yes |
| POSIX | PosixDoubleRoot | `//host/logs` | `//` | Yes |
| Windows | DriveRelative | `C:logs` | `C:` | No |
| Windows | CurrentRoot | `\logs` | `\` | No |
| Windows | DriveRoot | `C:\logs` | `C:\` | Yes |
| Windows | ShareRoot | `\\server\share\logs` | `\\server\share\` | Yes |

- POSIX recognizes only slash. Preserve exactly two leading slashes as a distinct lexical root
  without assigning network meaning. Collapse three or more to one. A backslash or colon is data.
- Windows accepts slash and backslash as separators and emits backslash. A drive is one ASCII
  letter and a colon. Preserve letter case. A drive-relative first component follows the colon
  directly. A single initial separator is rooted on the current drive. Never invent a drive.
- Exactly two initial Windows separators introduce a UNC server and share. Require both nonempty
  with exactly one intervening separator. Neither may be `.` or `..`. Reject three or more initial
  separators. Preserve the server and share as one indivisible anchor with a trailing separator.
  Reject device namespaces beginning with two separators, ? or . and a separator as Unsupported.
  Reject colons outside the drive prefix as InvalidPath, including alternate stream syntax.
- The distinctions follow [Microsoft's Windows path forms](https://learn.microsoft.com/en-us/dotnet/standard/io/file-path-formats).
  The accepted subset, canonical spelling and comparison policy are library choices. No reserved-name,
  length, trailing-dot or device-name safety check is implied. IO.Files must enforce host restrictions.
  Every operation rejects U+0000. No Unicode normalization, case folding or trimming is performed.

## Operations

**Clean** collapses repeated separators after the anchor, removes . and cancels each .. against
a preceding ordinary component. Keep unmatched .. in Plain and DriveRelative paths. At an anchored
root discard excess parents, including at CurrentRoot and ShareRoot. Strip trailing separators
except on canonical roots. An empty Plain result becomes ".". A drive-relative result with no
components becomes "C:." for drive C. Cleaning is idempotent. It can change the file reached
through a symlink or a trailing slash. IO.Files must never invoke Clean implicitly.

**Join** validates both inputs and accepts only a Plain child. Reject another root or drive with
AnchoredChild, even when the drive matches. Combine components, preserving the base anchor, then
clean once. Empty child returns Clean(base). Empty base returns Clean(child). Joining "C:" and
"build" yields "C:build". An initial .. may remove a base component. Join is unsuitable for sandboxing.

**Base, Dir and Extension** work on the cleaned spelling. Base returns the last component or empty
for an anchor alone, including a drive with no components. For Plain "." return ".". Dir removes
one final component, preserving the anchor. For an anchor alone return its cleaned spelling. A lone
Plain component has Dir ".". Dir("..") is "." since Dir removes a component rather than resolving
a parent. A directory's trailing separator does not request an empty name.

Extension examines only Base. Return the last dot and everything after it when an earlier non-dot
character exists and at least one character follows the dot. Otherwise return empty. Thus ".env"
and "name." have no extension, ".env.local" has ".local", and "a..b" has ".b". A suffix preserves
case. Extension is a lexical convenience and cannot identify a file's content type.

**Relative** requires two fully qualified paths in the selected flavor. Clean both. Compare anchors
and components exactly by scalar, including drive, server and share case. If anchors differ return
DifferentRoot. Remove the longest common component prefix. Emit one .. for each remaining directory
component, followed by the remaining target components. An empty result becomes ".". For every
success, Join(flavor, fromDir, result) must equal Clean(flavor, target). Component comparisons
are deliberate textual comparisons even on case-insensitive filesystems. No attempt is made to
predict where the host would navigate through links or case aliases.

## Errors and implementation gates

Validate flavor first, then inputs left to right. For each input check embedded NUL, unsupported
namespace, then malformed root or component syntax. Next check operation constraints, then output size.

| Named status | Meaning |
|---|---|
| InvalidFlavor | Unknown flavor constant |
| InvalidPath | Embedded NUL, malformed UNC or unsupported colon placement |
| Unsupported | Windows device namespace |
| AnchoredChild | Join child has a root or drive |
| NotQualified | Relative needs context for at least one argument |
| DifferentRoot | Qualified anchors differ |
| TooLarge | Required output length exceeds the supported STRING range |
| NoMemory | Explicit component allocation refused. Release temporary lists and preserve the output. |

Use checked lengths and linear traversal in the total input and output size. A component stack
may require linear temporary storage. Avoid repeated rescans or concatenating a growing prefix.
Retain only owned STRING values after return. The implementation scans each input into a temporary component stack.
Parent cancellation removes the top entry. Rendering consumes the stack iteratively and
checks the remaining scalar budget before each append. The current 64-bit bound is
(2^63 − 1) DIV 4 scalars. TooLarge describes a result outside that bound. Exhausting
the runtime heap can still trap at a smaller size. This API handles paths
representable in STRING. Arbitrary non-UTF-8 filesystem names need a separate byte-preserving contract.
Defer host defaults, directory traversal, link resolution, URI rules and secure relative opens to
their respective layers.

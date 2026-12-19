# Process.Children · acceptance cases

[Contract](PROCESS-CHILDREN.md) · [Client](../../tests/process/src/Main.ob) ·
[Harness](../../tests/process/check.capt)

The same executable runs as parent and helper. In inspect mode the child
pauses on a pipe while the harness reads exact Linux argv, environment and
descriptors from /proc. This avoids re-encoding entries or requiring an
environment enumeration API. The exit and signal oracle uses subprocess.

| ID | Probe | Required result |
|---|---|---|
| PX01 | Start helper `exit 0`, Wait with Time.MaxWaitMillis | Ok, Exited 0, Succeeded. Active becomes FALSE. A second Wait returns Inactive and preserves the outcome. |
| PX02 | Exit statuses 1, 2, 42, 255 and 256 | Exited 1, 2, 42, 255 and 0 on Linux (low eight bits). Never Succeeded for nonzero. |
| PX03 | Arguments "", " ", "café 🙂", "--", "-x", "a b", "$HOME", "*", "'q'" | Child echoes nine exact byte strings in order. Argument zero is the program spelling. No expansion or splitting. |
| PX04 | count −1, LEN+1; element beyond count containing U+0000 | Invalid for the first two. The third succeeds because the element is never read. |
| PX05 | Empty program, program with U+0000, argument with U+0000 | Invalid before host access. Child unchanged and inactive. No process created. |
| PX06 | Environment `=x`, `A`, `A=1` twice, `B` with U+0000 in name or value; disposition 2 | Invalid before host access. |
| PX07 | `/nonexistent/tool`, `/`, a 0644 file, a 0755 file of random bytes, one 131,073-byte argument | Missing, Denied, Denied, Unexecutable, TooLarge. No child, zombie or descriptor remains (check `/proc/self/fd` count before and after). |
| PX08 | Start into an active Child | Busy. Exactly one helper process exists. |
| PX09 | Helper `block` with inherited stdin kept open; Wait 0, then Wait 50 | Pending twice. The second returns no earlier than 50 ms by Time.Since. Outcome preserved. |
| PX10 | Then Kill and Wait | Ok, then Ok with Signalled 9. |
| PX11 | Terminate a blocked helper, then Wait | Ok, then Signalled 15 on Linux and macOS. Windows: Terminate returns Unsupported and the child remains active. |
| PX12 | Helper `exit 7`; harness confirms the zombie in `/proc`; Kill; Wait | Kill returns Ok. Wait reports Exited 7, not Signalled. |
| PX13 | Wait, Kill and Terminate on a zero Child, a collected Child and a stale copy | Inactive. A stale copy stays Inactive after a new Start reuses the same record or OS process ID. |
| PX14 | Wait with −1 and 2147483648 on an active child | Invalid. Child still active; a later Wait collects it. |
| PX15 | Start `env`; StartWith `env` and entries `A=1`, `B=x=y`, `C=` | No entries; then exactly those three entries in order with values "1", "x=y" and "". |
| PX16 | StartWith Discard for output, `flood 1048576` | Exited 0. The parent's stdout receives no bytes. Discard input with `block` exits on immediate EOF. |
| PX17 | Helper `fds` with Inherit for all streams | Exactly descriptors 0, 1 and 2 (plus the one used to list them). |
| PX18 | Parent launched by the harness with SIGCHLD ignored | Wait returns Ok with kind Unknown and code −1. Never Exited 0. |
| PX19 | End of the parent client | The harness finds no children of the parent in `/proc/<pid>/task/<pid>/children` before releasing it. |
| PX20 | `--heap none` client importing Process.Children | Rejected at compile time with the NeedsHeap diagnostic. |

Interrupted waits (EINTR) need a caught signal in the parent. The Oberon
runtime installs none, so that path is platform evidence in the Host.Children
runtime tests, not a stdlib case.

## Platform qualification

Run the same cases on each target. A Linux pass qualifies only Linux
x86-64. macOS and Windows stay untested until their providers run this suite.

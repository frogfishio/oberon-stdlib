# Changelog

Version 1.x never removes a name and never changes what one does. See
[Which version to ask for](README.md#which-version-to-ask-for).

## 1.2.0

- `Net.UDP.Watch`, `Modify` and `Unwatch` put a UDP socket into a set of
  Host.Events, as those of `Net.TCP` do for a connection. So a program can wait
  for UDP messages and connections at once.

## 1.1.0

- `Bytes.Builder` is new. It collects bytes, UTF-8 text, numbers and
  hexadecimal digits one after the other and hands them over as one BYTES
  value, with an optional limit that is answered once, at the end.
- `Text.Encode`, `Text.Decode` and `Text.Substr` work in blocks. A text of
  1 MiB takes 24 ms to encode instead of 966, 61 ms to decode instead of
  1,290, and 37 ms to cut a part from instead of 938 (Linux x86-64, Oberon
  1.3.0). Their results are the same as before. With a character 0X in
  every few characters, `Decode` and `Substr` are about as fast as in 1.0.0.
- `Path` cuts its parts with `Text.Substr`.
- The documents say that a link cannot be opened as a directory, and what to
  open instead.
- `oberon doc` explains every module, constant, type and procedure: what a call
  does, what each status means, and what is unchanged after a failure.
- `Text.Builder` and `Text.Join` say how to join in a loop without copying the
  text each time.
- LIMITS.md gives a reason for every fixed number in the code, and says what
  happens there. The review for 1.0 that stood in it is in RC4.md.

## 1.0.0

- The first release.

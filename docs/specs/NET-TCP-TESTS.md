# Net.TCP acceptance tests

From the repository root, run with permission to use local IPv4 and IPv6 sockets.

```sh
bosun tcp std=$CAPTAIN/std debug=$OBERON_DEBUG release=$OBERON_RELEASE \
  gritpack=$GRITPACK scratch=$TMPDIR
```

The client and server run in one native Oberon program. The runner copies
Frames.ob from the frames example into the disposable test package. No
external server, fixed port, sleep or scripted socket is involved. Each
event wait is bounded at three seconds and the client at thirty seconds.

Repeat these cases on 127.0.0.1 and ::1.

1. Refuse a zero backlog. Bind port zero, query the assigned port and
   reject a second listen on the live destination. Empty accept returns
   IO.WouldBlock. Connect, await listener readiness and finish any pending
   connection after writable readiness. Check both local ports.
2. Reject live accept and connect destinations. Modify a registration
   and receive its new token. Remove the registration. An empty live
   stream would block, a zero request succeeds, and invalid ranges
   transfer nothing and leave the buffer intact.
3. Encode two consecutive frames with binary payloads and send one byte
   per write. Read one byte per call. The client shuts down writes.
   Only after EOF does the server decode and echo the bytes, then shut
   down writes. The client decodes both echoes and observes clean EOF.
   A second positive read still reports IO.End.
4. Close both ends, reject a second close and reuse the records. Read
   and close through an old alias must report IO.Closed. Close the listener
   through a copy and keep using the accepted stream.
5. Request 65,537 bytes, one above the Linux host transfer cap. Require
   a short first write, resume by actual progress and compare every byte
   on the receiving side with guard bytes around the destination.
6. End the second connection one byte short. The decoder must return
   one complete frame followed by Frames.Truncated at transport EOF.

## Listener groups and socket options

18 December 2026 · Linux x86-64. Both compiler snapshots passed all four
targeted suites and all seven alternate-status network suites.

- [TCP](../../tests/tcp/src/Main.ob) enables TCP_NODELAY on
  both ends, disables it on the client and rejects inactive and stale
  aliases. Pending connects report Busy until Finish succeeds.
  [Error cases](../../tests/tcp/src/Errors.ob) reset the peer
  with unread input. The client consumes the reset and survives a failed
  write with zero progress. Refused connections cannot become successful
  on a second Finish.
- AsyncIO.Net rejects a
  listener, toggles connected streams and changes the setting while a
  read future and watch remain pending. The second client still progresses.
- Workers binds two processes
  on one ephemeral port for each loopback family. Both must answer within
  128 connections. Reap one cancelled child, request two more replies
  from the survivor, reap its clean exit and bind exclusively. Verify
  exclusive and shared listeners cannot mix in either order.

```sh
bosun tcp std=$CAPTAIN/std debug=$OBERON_DEBUG release=$OBERON_RELEASE \
  gritpack=$GRITPACK scratch=$TMPDIR
bosun networkStatuses std=$CAPTAIN/std debug=$OBERON_DEBUG release=$OBERON_RELEASE \
  gritpack=$GRITPACK rustc=$RUSTC scratch=$TMPDIR
```

The async-io-net, async-io-files and workers suites belong to other packages.

| Snapshot | SHA-256 |
|---|---|
| debug | `7e4152d6430ffae1aad1c66c1a5bafc4fc533bbaa594940485d5b443c3342498` |
| release | `fba478cbb2a8b2998849907276c3e99f1b82d5b44f60a690f1edd71726791c67` |
| platform | `015e95c08d26941f2db69937b8d6df39c7b767a88bcb67a89ff73d7b25f38d49` |
| standard | `e372b7c712bbc6344c91dff19513b4a32a2bf214ca7b3e71aec7935a896278e1` |
| alternate | `4335d3e88cb573b6f70462c290fe40926a3ed82cd4e8d6baf0a31b555ed2870d` |

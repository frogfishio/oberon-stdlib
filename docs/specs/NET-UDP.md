# Net.UDP

The pure Oberon API uses checked Host.UDP for real Linux sockets.
The test provider is never copied into the published library.

## Socket contract

Bind(socket, local) acquires a socket for one IP.Endpoint family. Use port
zero for an ephemeral assignment. Port(socket, port) publishes the actual
port on success. Copies alias one identity. Close(socket) invalidates all
copies. Reusing a closed record never revives a stale copy.

SendTo(socket, peer, src, start, count) submits exactly one datagram.
IO.Ok means the entire message was accepted locally. IO.WouldBlock means
retry the whole message later. Never retry a suffix. Port zero as a
destination and invalid ranges return IO.InvalidRange. Other-family
destinations return UDP.WrongFamily. UDP.TooLarge covers a payload beyond
65,507 IPv4 or 65,527 IPv6 bytes and smaller host message limits.

ReceiveFrom(socket, dst, start, count, peer, n) consumes at most one
datagram. Treat the status as authoritative.

| Status | Result |
| --- | --- |
| IO.Ok | Complete message and sender. n may be zero. |
| IO.Truncated | The prefix of length n fills the requested range. The suffix is discarded. Sender is valid. |
| IO.WouldBlock | No datagram available. n is zero and peer unchanged. |
| IO.InvalidRange | Invalid destination range. Nothing consumed. |
| IO.Closed, IO.Failed, UDP.Busy | Closed identity, OS failure or busy identity. |
| IO.ProviderError | An impossible provider result such as stream EOF. |

A zero-capacity receive consumes one message. It distinguishes an empty
message from a truncated nonempty one. On every unsuccessful receive
other than truncation, n is zero and the previous peer is retained.

## Readiness adapter

The separate Readiness source file bridges to a caller-owned Host.Events set
without exposing a socket handle. Watch(events, socket, interest, token) and
Modify use Readable, Writable or Both and a unique positive token.
Unwatch(events, socket) removes the registration and leaves the socket and its
messages alone. Close removes it too. A wakeup permits another attempt and
does not guarantee progress. `tests/udp/src/Ready.ob` tests this on the
loopback address. The test provider has no events, so its run leaves it out.

## Binary addresses

IP.ToOctets(address, data) writes a fixed IP.Octets value in network
order. IPv4 uses the first four bytes with a twelve-byte zero tail.
IP.FromOctets(family, data, address) reads four or sixteen bytes and
rejects unknown families without modifying address. These calls avoid
per-message string formatting, parsing and managed allocation.

## Acceptance

Run `bosun udp` at the repository root (arguments as in the [README](../../README.md#running-the-tests)); its `native` entry runs this check. The test
provider has two socket slots and two queued messages per socket, each up
to 32 bytes. It simulates queue pressure and identity reuse. Both address
families exercise an empty packet followed by a truncated binary packet,
reply to the returned sender, zero-capacity receives, guard bytes, invalid
ranges, oversized payloads, wrong-family sends and stale copies.

The `host` entry of the same suite runs
actual loopback. It uses the same client without the synthetic queue-full
and provider-specific 32-byte limit assertions. The default runner lists this check as pending until the platform
declares Host.UDP. Explicit selection always attempts the host check.


The alternate status profile
also checks that a provider-level size refusal maps to UDP.TooLarge and
a full queue maps to IO.WouldBlock even when the public status numbers
change. After close and slot reuse a stale receive must return IO.Closed,
set the count to zero and leave the peer unchanged.

## Native evidence

18 December 2026 · Linux x86-64. The real udp-host client passed IPv4 and
IPv6 loopback on both compiler snapshots with ordinary and alternate public
status numbers. These were targeted checks. The synthetic provider runs
separately and supplies deterministic backpressure.

| Snapshot | SHA-256 |
|---|---|
| Debug | `69cc1b9d7acb730fa83a7cebf494d33831eb141634c3ef0ef88b0470f0977bb7` |
| Release | `c71516190f483df777f99fd3f2817eb81369e4a9f779099cac9ad7a2eb18036a` |
| Platform | `015e95c08d26941f2db69937b8d6df39c7b767a88bcb67a89ff73d7b25f38d49` |
| Ordinary inputs | `63277fd424bfbdabd5657eab66f75313c0ab72362726596a2fb02d5c9a1102cd` |
| Remapped inputs | `1934f8b49d25f0921c3ef896761e787aff4fb2db5f8ce3adb645d69e678d9157` |

Run both profiles from the repository root. The `host` entry also runs the alternate status profile through the network status control.

```sh
bosun udp debug=$OBERON_DEBUG release=$OBERON_RELEASE \
  gritpack=$GRITPACK scratch=$TMPDIR
bosun networkStatuses debug=$OBERON_DEBUG release=$OBERON_RELEASE \
  gritpack=$GRITPACK rustc=$RUSTC scratch=$TMPDIR
```

## Host contract requested by stdlib

Proposed Host.UDP operations all return INTEGER. H is VAR Handle sharing
the Host.Events identity model, I is INTEGER, O is VAR INTEGER, B is
ARRAY OF BYTE and D is VAR ARRAY OF BYTE.

```text
Bind(H socket, I family, B address, I port)
Port(H socket, O boundPort)
SendTo(H socket, B address, I port, B src, I start, I count)
ReceiveFrom(H socket, D dst, I start, I count, D address, O port, O copied)
Close(H socket)
```

Use nonblocking, family-specific sockets and 16 network-order address
bytes with IPv4 in the first four positions. Families are 4 and 6.
Validate all ranges and output aliasing before consuming a message.
Reuse Host.Net status codes except 1 is forbidden. Return 2 on truncation
with the sender and copied count, 12 on message-too-large. Successful
zero-length transfers still submit or consume one datagram. Would-block
returns 3 with no transfer. Failures report zero copied. Enable readiness
on the same opaque handle.

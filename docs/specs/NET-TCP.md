# Net.TCP

Linux nonblocking TCP over [Net.IP](NET-IP.md). The Oberon module uses
the compiler platform’s Host.Net and Host.Events bindings. Numeric endpoints
avoid DNS and keep the port separate from the address until the host call.
No background thread, event loop or implicit retry is started.

## Ownership

Listener and Stream are distinct opaque records. Use fresh or closed
destinations. Copies alias one host identity. Closing any copy invalidates
the others. Reusing a record for a new connection never revives a stale
copy. Assigning over a live record can lose the only reference to it, so
close resources explicitly. There is no automatic close at scope exit.

- Listen(listener, local, backlog) binds an IP.Endpoint. Backlog must be
  positive and fit a signed 32-bit integer. Port zero requests an ephemeral
  port. Port(listener, port) reads the assigned number.
- ListenShared(listener, local, backlog) opts into Linux SO_REUSEPORT.
  Each process binds the same address, family and concrete port under the
  same effective user ID. Each owns a separate queue and closes its own
  listener. Use ordinary Listen for exclusive binding. See the
  worker startup protocol.
- Accept(listener, stream) returns IO.WouldBlock when the queue is empty.
  Only IO.Ok acquires a stream. CloseListener(listener) stops acceptance
  and leaves previously accepted streams usable.
- Connect(stream, remote) returns IO.Ok for immediate success. On
  IO.WouldBlock the stream is pending and owned by the caller. Wait for
  writability or an error, then call Finish(stream). Repeat the wait if
  Finish returns IO.WouldBlock. On terminal failure close the pending
  stream. Do not retry Connect on it.
- SetNoDelay(stream, enabled) synchronously enables or disables TCP_NODELAY
  on a connected or accepted stream. Use it after successful Connect, Finish
  or Accept. IO.Busy means pending or failed, IO.Closed means inactive or stale,
  and IO.Failed means the socket option failed. Ownership stays with the caller.
- LocalPort(stream, port) queries a connected stream. ShutdownWrite(stream)
  sends EOF after queued bytes. The read direction remains available.
  Close(stream) releases a connected, pending or failed stream.

## Transfers and status

ReadSome(stream, dst, start, count, n) and WriteSome(stream, src, start,
count, n) borrow byte arrays for the call. The range starts at zero-based
start and spans count bytes. An invalid range returns IO.InvalidRange.
A valid zero count on a connected stream succeeds with zero progress.
A positive request can succeed with fewer bytes than requested. Advance
only by n. A non-success status reports zero progress.

| Status | Action |
| --- | --- |
| IO.Ok | Use the reported progress or acquired resource. |
| IO.End | The peer has ended its writes. Finish processing buffered input. |
| IO.WouldBlock | Wait for readiness before retrying the operation. Use Finish for pending Connect. |
| IO.Closed | The identity is inactive or stale. |
| IO.Failed | An OS operation failed. Close any resource still owned. |
| IO.InvalidRange | Correct the arguments. |
| TCP.Busy | The destination is live or the operation is incompatible with the current resource state. |

## Readiness adapter

The separate Readiness source file bridges to a caller-owned Host.Events
set without exposing a socket handle. Watch(events, stream, interest, token)
and Modify use Readable, Writable or Both and a unique positive token.
WatchListener(events, listener, token) requests readable acceptance.
Unwatch(events, stream) and UnwatchListener(events, listener) remove
registrations. Closing the underlying socket removes its registrations.

Host.Events.Wait reports readiness, errors or hangup. A wakeup permits
another attempt and does not guarantee progress. The caller chooses timeout,
cancellation and dispatch policy. See [the native tests](NET-TCP-TESTS.md).

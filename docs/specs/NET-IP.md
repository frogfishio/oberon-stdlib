# Net.IP

Import `IP := Net.IP`. Address, Endpoint and Prefix are opaque, copyable
values with no borrowed storage. Parsing indexes the input STRING directly.
Formatting uses a fixed local buffer and returns an owned STRING. No host
package, DNS, interface lookup or socket is involved.

All parsers and checked constructors take the destination last and return
BOOLEAN. FALSE leaves the previous value untouched. Check success before
using a destination. The default values denote 0.0.0.0, 0.0.0.0:0 and
0.0.0.0/0 respectively.

## Addresses

- Parse(text, address) accepts four decimal IPv4 octets or eight IPv6
  groups of one to four hexadecimal digits. One double colon may stand
  for one or more groups of zeros. A final IPv4 dotted quad occupies two
  groups. Bare addresses exclude brackets, ports, zone IDs and prefixes.
- Format(address) emits dotted decimal for IPv4. IPv6 follows the
  [RFC 5952 rules](https://www.rfc-editor.org/rfc/rfc5952#section-4)
  for lowercase digits, minimal groups and compression of the first
  longest zero run of at least two groups. Only IPv4-mapped IPv6 uses a
  dotted suffix, for example `::ffff:192.0.2.1`.
- Family(address) returns IPv4 or IPv6. Equal(a, b) compares both family
  and bits. A mapped address remains IPv6 even when compared to the IPv4
  address in its suffix.

All decimal fields use ASCII digits without signs, whitespace or leading
zeros except the single digit 0. Hexadecimal groups accept either case
and leading zeros. Parsers require the entire input to match.

## Endpoints

ParseEndpoint(text, endpoint) requires an IPv4 address followed by a colon
and port, or an IPv6 address in brackets followed by a colon and port.
For example, `127.0.0.1:0` and `[::1]:65535` are valid. A port is mandatory.
MakeEndpoint(address, port, endpoint) accepts 0 through 65535. Use
EndpointAddress(endpoint, address) to copy the address and Port(endpoint)
to read the integer. FormatEndpoint(endpoint) returns the canonical spelling.

## CIDR networks

ParsePrefix(text, prefix) accepts a bare address, slash and decimal bit
length. PrefixOf(address, length, prefix) accepts 0 through 32 for IPv4
and 0 through 128 for IPv6. Both clear host bits. FormatPrefix(prefix)
returns the network address and length, so `192.0.2.255/25` becomes
`192.0.2.128/25`. Network(prefix, address) copies the masked address.
PrefixLength(prefix) returns the bit length.

Contains(prefix, address) requires the same family and matching high bits.
Both endpoints of the range are included. A zero-length prefix matches
its entire family. A full-width prefix matches just one address.

See the [acceptance tests](NET-IP-TESTS.md).

## Network-order bytes

ToOctets(address, data) fills a 16-byte IP.Octets array. IPv4 occupies
the first four bytes and the rest are zero. FromOctets(family, data,
address) reads four or sixteen bytes and preserves address on an unknown
family. The [datagram tests](NET-UDP.md) cover both conversions.

# Net.IP acceptance tests

From the repository root, run both pinned native clients with each compiler.

```sh
bosun ip std=$CAPTAIN/std debug=$OBERON_DEBUG release=$OBERON_RELEASE \
  gritpack=$GRITPACK scratch=$TMPDIR
```

The first client checks the public API directly.

- Round-trip unspecified, loopback, maximum, uppercase, compressed and
  mixed addresses. Keep a single zero group visible, break compression
  ties on the left and use dotted notation for mapped IPv6 addresses.
- Reject missing and extra fields, invalid digits, padding, signs,
  whitespace, embedded NUL, oversized components, repeated compression,
  misplaced dotted quads, zone IDs and names. Preserve the destination.
- Round-trip all 65,536 ports on IPv6 loopback. Exercise IPv4 port zero,
  the longest mixed IPv6 input with port 65535, missing brackets and
  invalid ports. Keep the previous endpoint on failure.
- Clear host bits, reject invalid lengths and preserve a previous network.
  Keep IPv4, IPv6 and mapped IPv6 membership distinct even for /0.

The second client's expectations are generated independently from the address rules in `tests/ip/check.capt`.

- Rotate through all 256 values at each IPv4 octet. Cover all 256 patterns
  of zero and nonzero IPv6 groups using uppercase, padded inputs. Reparse
  canonical output and round-trip each address as an endpoint.
- Check all 33 IPv4 and 129 IPv6 prefix lengths. Compare the normalized
  CIDR spelling, include the first and last address, and for each nonzero
  length flip the last network bit to produce an excluded address.

"""Fail unless the given Windows program carries an Authenticode signature."""

import struct
import sys

with open(sys.argv[1], "rb") as f:
    data = f.read()
optional = struct.unpack_from("<I", data, 0x3C)[0] + 24
directories = optional + (112 if data[optional : optional + 2] == b"\x0b\x02" else 96)
# Entry 4 is the certificate table; unlike the others it holds a file offset.
offset, size = struct.unpack_from("<II", data, directories + 4 * 8)
if not size or offset + size > len(data):
    raise SystemExit(f"not signed: {sys.argv[1]}")

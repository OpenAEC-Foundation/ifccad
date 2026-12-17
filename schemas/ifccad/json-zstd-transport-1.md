# IFCCAD JSON Zstd transport 1 (draft)

This optional drawing transport carries the existing IFCCAD projection in
IFCX JSON. It is independent of [CBOR transport 1](cbor-zstd-transport-1.md).
The CBOR reader still requires CBOR. Neither the JSON profile nor CBOR mapping
changes. This does not define compression for general IFCX packages.

A file contains one ordinary Zstandard frame (magic 28 B5 2F FD) with a
content checksum and no dictionary or dictionary ID. Content size is optional.
Reject invalid checksums, reserved header bits, trailing bytes, additional
frames, skippable frames and nested compression. The uncompressed payload is
one complete UTF-8 IFCCAD JSON object accepted by the strict JSON reader.
Its profile identifier is unchanged. No private prefix is added.

The drawing reader selects this transport by frame signature and JSON object
start after decompression, ignoring leading JSON whitespace. It checks the
frame, output limit and profile independently. Default limits are 512 MiB
compressed, 512 MiB decoded and a 128 MiB window. The writer emits content
size and uses level 3. Encoded byte identity is not a compatibility guarantee.
The writer strictly reads back the JSON and verifies that the frame restores
those exact validated bytes.

The extension .ifccad may also contain plain JSON, plain CBOR or CBOR
transport 1. Applications keep the encoding and compression choice separately.
The original IFCX graph is available through the JSON reader. Saving a typed
projection does not reproduce an arbitrary source graph.

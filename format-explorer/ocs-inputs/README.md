# Embedded Studio build inputs

The host uses the official Studio `v2026.49` source. The frozen lock selects
the Document, native IFCCAD and codec revisions recorded in
[`ocs-source.json`](../ocs-source.json), with the timer selection below.
The bundle record and browser processor must agree on profile `0.14.0` and
CBOR revision `14`.

## Frozen web timer dependency

The official Studio source is built with the frozen `wasmtimer` 0.4.3 registry
package and its `pin-utils` dependency. The upstream 0.4.5 lock selection stops
both short intervals in a minimal browser-only continuity regression, without
a drawing or renderer. The identical 0.4.3 probe continues. This integration
therefore retains the previously working timer version explicitly in the frozen
lockfile; no Cargo-cache edits, local source override or host source patch is used.
The official Document, native contract and codec revisions are unchanged. The
new host/worker assets must be rebuilt and qualified against this exact lock.

The bundle record includes `frozenLockSha256`. Assembly checks it against the
selected frozen lock as well as the main pins and asset hashes, so an old bundle
with unchanged Document/Studio pins cannot conceal a different timer dependency.

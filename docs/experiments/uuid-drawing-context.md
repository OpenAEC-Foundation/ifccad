# Rust UUID and ordering experiment

This opt-in path is the first Rust step after the [variant F composition
check](../../examples/experiments/ifcx-blocks/composition.md). It exercises
identity and ordering in isolation. It keeps existing block-instance payloads
and CAD placements. Inherited blocks, sparse attribute overrides, USD
transforms and the binary index remain separate stages.

## Using the context

```rust
use ifccad::experimental::UuidContext;

let mut context = UuidContext::default();
let bytes = context.encode(&drawing)?;
let (mut reopened, mut drawing) = UuidContext::load(&bytes, Default::default())?;
drawing.model.entities.reverse();
let updated = reopened.encode(&drawing)?;
```

Use a fresh context for each independent import. A context checks the drawing
number and header ID before reusing its bindings. Keep the returned context
with the same logical drawing during edits. Existing numerical IDs are scoped
by the drawing and object kind. Use the existing allocation APIs, since
replacing an object under the same numeric ID means editing that object.
A successful save drops removed bindings. Failed encoding leaves the previous
context intact. Applications that need to commit several contexts and a file
atomically can stage updates on clones and publish them after successful I/O.

The [reader and writer](../../src/ifccad/experimental/mod.rs) use a distinct
experimental import URI. Each node has a canonical, direct UUID path.
The generated v8 UUID reserves 90 random bits for a writing session, the
version and variant bits, and a 32-bit big-endian suffix starting at 1.
The next save allocates a fresh prefix only if new nodes need identities.
The issuer also changes prefix on overflow. Opening a file keeps its existing
canonical non-nil UUIDs, including UUIDs issued elsewhere.

For this transitional adapter each node also carries
`ifccad::experiment::nativeId`. This integer and the 0.15 drawing watermarks
allow reconstruction of the original CAD IDs from the file alone. They never
serve as IFCX child keys or references. This differs from the Python proof,
which held the mapping in memory. Parallel branches could allocate the same
native number for different UUIDs. The reader rejects duplicate native
identities within a domain. A future merge needs to reconcile local handles
before reconstructing the CAD projection.

## Ordering and validation

The drawing retains the named `model` role. Other dynamic child keys equal
their target UUID. Layouts and block definitions carry a complete
`ifccad::experiment::drawOrder` list, including an empty array when applicable.
Block attribute records use a separate `ifccad::experiment::attributeOrder`.
Array order maps to entity vector order. JSON object order and the order of
nodes in `data` do not affect drawing order.

IFCX fragment composition runs before CAD order validation. The default policy
replaces an entire list with the strongest opinion. Each listed key must
resolve to the same UUID and every child must appear exactly once.
A missing entry after adding a child, duplicate, dangling link, unexpected
order field or miskeyed child fails. Two valid conflicting reorders require
the caller to select `RejectConflicts` if last-writer-wins is inappropriate.
This phase provides no automatic concurrent merge.

## Scope and tests

The production 0.15 reader checks the recovered document, including on write.
The released entry points and file identifiers remain unchanged. The adapter
works on a fresh CAD projection and does not retain source fragment history.
Its reference mapping is scoped to the exercised CAD fields. Unsupported
node domains, including generated graphics and preservation collections,
fail explicitly. This is a correctness experiment with in-memory JSON
materialization. It makes no size or performance claim.

The [core tests](../../tests/experimental_identity.rs) use the nested block
fixture and the attribute gallery. The [Document test](../../crates/viewer/tests/experimental_uuid_document.rs)
calls the pinned Document API directly from the workspace package that owns
the dependency. It uses `import_ifccad_preserving` and
`export_ifccad_preserving`. The Document context links handles to numeric
entity IDs. The IFCCAD context links those IDs to UUIDs. Opening the saved
graph reconstructs the latter and importing its CAD document reconstructs
the former. This does not qualify the OCS UI, Explorer, physical DWG/DXF
roundtrips or identity preservation after a fresh CAD import.

```sh
cargo test -p ifccad --locked --lib experimental::
cargo test -p ifccad --locked --test experimental_identity
cargo test -p viewer --locked --test experimental_uuid_document
```

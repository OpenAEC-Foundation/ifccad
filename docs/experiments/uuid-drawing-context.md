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
The next save allocates a fresh prefix only for new node or child identities.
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

## Child keys and order

Each authored child relationship has its own UUID, including model space,
resources, layers, layout members, block members and attribute records.
The reader derives the model role from the layout kind. The writer issues node
and child UUIDs from the same allocator. The context records one parent and
one key for each owned target. A layer reference or block definition reference
still points directly to the target node.

In this example, the layout owns a circle through a child key ending in 03.
A path through the layout uses the key ending in 03. A direct reference to the
circle uses its path ending in 02. The fragment omits unrelated fields.

```json
{
  "path": "72586f67-240b-8aed-b273-000000000001",
  "children": {
    "72586f67-240b-8aed-b273-000000000003": "72586f67-240b-8aed-b273-000000000002"
  },
  "attributes": {
    "ifccad::experiment::drawOrder": ["72586f67-240b-8aed-b273-000000000003"]
  }
}
```

| Operation | Node UUID | Child key | Order |
| --- | --- | --- | --- |
| Edit geometry or assign another CAD layer | Same | Same | Same |
| Reorder siblings | Same | Same | Change the list |
| Move from model to paper space | Same | New | Update both lists |
| Delete and create with a fresh CAD ID | New | New | Remove old key and insert new one |
| Explicitly replace within the same parent | New | Same | Can stay unchanged |

Use `child_slot(target)` to inspect the binding. Use `encode_replacing` with
`EntityReplacement { previous, replacement }` only when the replacement plays
the same role. The old entity must disappear and the new entity must be fresh.
Transferring across parents fails. The adapter checks these structural rules.
The caller still decides whether the new object may receive prior overrides.
A plain save cannot infer that intent from the position in a vector.

Layouts and block definitions carry a complete
`ifccad::experiment::drawOrder` list, including an empty array when applicable.
Block attribute records use a separate `ifccad::experiment::attributeOrder`.
Both lists contain child keys. The reader looks up each key under its parent
to recover the target in vector order. JSON object order and the order of
nodes in `data` do not affect drawing order.

IFCX fragment composition runs before CAD order validation. The default policy
replaces an entire list with the strongest opinion. Each listed key must
resolve to an existing target and every child must appear exactly once.
The CAD projection rejects duplicate ownership, reused keys across authored
relationships, collisions with node identities and unexpected order fields.
Two valid conflicting reorders require the caller to select `RejectConflicts`
if last-writer-wins is inappropriate. This phase provides no automatic
concurrent merge. The adapter uses `urn:example:ifccad:experiment:uuid-slots-2`.
Regenerate earlier experimental files with the new writer.

## Inherited occurrences in the separate composition test

The [Python fixture](../../examples/experiments/ifcx-blocks/check_slots.py)
also assigns keys to previously named roles such as embedded MText. It rewrites
override paths before changing the children. The [composer test](../../examples/experiments/ifcx-blocks/compose_slots.ts)
uses the pinned buildingSMART implementation from the variant F check.

An instance inherits the same keys as its definition. A local change to
`children[key]` selects a different circle only in that instance. The inherited
order remains valid and a change to the definition's order still reaches both
instances, in either layer order. The key alone cannot identify an occurrence.
The instance path supplies that context.

When CODE is replaced with another CODE of height 7, the existing override
still supplies A-01. Changing the tag to OTHER under that key also carries
A-01 over. The example CAD check catches that unintended transfer and an
orphan override after deletion. A future Rust implementation of inheritance
will need to check override targets and role compatibility after composition.
The single-owner constraint above applies to the native CAD projection.
It does not prevent repeated inherited appearances of a definition member.

```sh
python examples/experiments/ifcx-blocks/check_slots.py out-slots --ifc5 /path/to/IFC5-development
```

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

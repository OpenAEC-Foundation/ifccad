# Opt-in Rust API for UUID drawings and draw order

The Rust adapter now includes [variant F](../../legacy/experiments/ifcx-blocks/README.md)
in experimental JSON and compact snapshots. Use the native document as the editing and CAD exchange boundary.
The native writer targets 0.16 and the native reader also accepts 0.15.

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

## OpenAEC week schema

The [reader and writer](../../src/ifccad/experimental/mod.rs) target
the development CAD modules prepared against [ifcx-schema b897f79](https://github.com/OpenAEC-Foundation/ifcx-schema/tree/b897f79a5f6e2ac787c24a7847cab82fe93da749).
The default development import is `urn:openaec:schema:ontwikkeling`, as in
the [house](../../tests/fixtures/week/ifccad-huis.ifcx) and
[block attributes](../../tests/fixtures/week/ifccad-blokattributen.ifcx)
examples. The files have empty inline `schemas`. The drawing's own
`header.dataVersion` is separate from the schema version.

For a numbered week, supply a trusted local copy of that release's
`openaec.ifcx`. The reader checks the version, release URL and pinned
declarations offline. Existing releases through 2026.52.1 predate this
profile. The selected import survives JSON and compact saves.

```rust
use ifccad::experimental::{UuidContext, WeekSchema};

let schema = WeekSchema::from_ifcx(&schema_bytes)?;
let (mut ctx, drawing) =
    UuidContext::load_with_schema(&drawing_bytes, Default::default(), &schema)?;
let updated = ctx.encode(&drawing)?;
let mut other = UuidContext::with_schema(schema);
let first_save = other.encode(&another_drawing)?;
```

The [pin](../../schemas/drafts/ifccad-week.ifcx) includes the CAD definitions
from both the IFCCAD and DWG modules. Keep all 111 names starting with
`ifccad::` and `usd::xformop` when refreshing it. Copy the house and
attribute examples unchanged. The shared repository owns the definitions.

## Mesh, raster and DWG exchange

Keep `ifccad::geom::mesh` as the editable source while the common IFCX USD
module carries only points and flattened indices. For example, the same
seven indices admit face counts [4, 3] and [3, 4]. **Move mesh geometry to
the shared USD schema** when it can carry face boundaries, crease edges and
sharpness, and subdivision semantics. Keep any remaining CAD-specific level
as a separate property. Before switching, roundtrip mixed polygons, explicit
and omitted sharpness, and millimetre details around (155000, 463000) m.
When exporting [OpenUSD points](https://openusd.org/release/api/class_usd_geom_point_based.html)
to float32, use local coordinates and a double precision translation where
needed. Avoid a second editable copy of the triangulation.

`ifccad::image` refers to its source by UUID. The only weekly placement is
the local `usd::xformop.transform`. Preserve the two pixel steps without
normalization, including shear and reflection. Row three is the normalized
cross product of rows one and two. Row four is the lower-left origin.
An omitted local opinion uses ordinary inheritance or identity. Block bases
are applied once. Reject collinear axes, non-affine matrices, a noncanonical
normal or duplicate native placement fields. Size, upper-left clip coordinates
(including half-pixel edges), display settings and source stay with the image.
Native JSON and CBOR retain the origin and pixel-step fields required by
the exchange adapter.

### Structured preservation

The drawing owns one `ifccad::preservation` collection. Its independent
child keys address `ifccad::preservationRecord` nodes. Each record selects
one content form after composition, either an inline payload, a reference
to shared storage, or structured DWG fields. Native and structured records
can coexist. Each source ID is local to this collection. The Document
adapter currently accepts one structured DWG source alongside native
providers and assigns a free alias on first import.

An `ifccad::opaqueEntity` occupies a normal slot in the layout or block
draw order. Its record and optional native layer and line pattern use
UUIDs. Its complete record points back through `subject`. Required storage
backing must resolve to a shared record from the same source. The native
reader checks the complete graph on every save. Provider bytes, predicates,
source keys and condition baselines remain unchanged.

A supplement uses bindings. Native POLYLINE bindings and conditions can
retain a missing target. The original UUID stays reserved across saves,
even after a replacement takes over the old slot. On fresh open a missing
target receives a private number below the allocation watermark without
creating a live node. The [regressions](../../tests/support/experimental_preservation.rs)
exercise shared backing, removal, replacement, opaque entities, POLYLINE
conditions and mixed drawings. Storage alone cannot authorize CAD replay.

The adapter converts declared `dwg::*` content to structured DWG version 2.
A supplement uses the reserved `nativeSubject` binding to locate the
current CAD node. The mapping requires that binding to resolve for conversion
back to the Document vocabulary. Other bindings such as `extensionDictionary`
and named dictionary entries target records outside drawing order. The
structured adapter checks unknown dependency coverage and empty conditions.
Use `ifccad::preservation::dwg::xdata` and `ifccad::preservation::dwg::reactors`
for independent edits on the same record. Each ordered list is replaced
as a unit. Coupled fields and the version stay in `ifccad::preservation::dwg`.
Keep group codes and values in order, including repeated codes.

When Document provides a named handle table, the source CAD nodes carry
`ifccad::preservation::dwg::handle` with a source ID and a canonical uppercase
hexadecimal value. The named table still represents entries such as
LTYPE/Continuous. Read the local handles before block expansion. A block
member's source identity never propagates to an occurrence. New objects
in a reopened drawing use the ordinary allocator. The reader rejects
conflicting handles, unresolved reactors and dangling XDATA 1005 references.
Binary and vendor-specific dependencies still need provider verification.

The [native fixture](../../tests/fixtures/week/dwg-records-native.ifcx) is a
synthetic physical DWG readback captured with [Document PR 49](https://github.com/HakanSeven12/opencaddocument/pull/49)
at `72d61f1e` and IFCCAD `e2630d9e`. It includes a linked raster, creased
mesh, XDATA and a dictionary with an XRECORD. It tests the boundary without
adding a CAD runtime to the core. Other additional IFCX content remains
outside this adapter. Native JSON and CBOR retain it. See
[issue 48](https://github.com/OpenAEC-Foundation/ifccad/issues/48) for
independent work on editable layers and general references.

## Identity and local handles

Direct nodes have canonical UUID paths.
An override addresses the occurrence followed by one or two child keys.
The generated v8 UUID reserves 90 random bits for a writing session, the
version and variant bits, and a 32-bit big-endian suffix starting at 1.
The next save allocates a fresh prefix only for new node or child identities.
The issuer also changes prefix on overflow. Opening a file keeps its existing
canonical non-nil UUIDs, including UUIDs issued elsewhere.

Without source handle reservations the reader assigns drawing-wide CAD handles in UUID order,
starting at 16 to leave room for the built-in records of a CAD document.
Entities (including INSERT attributes), layouts, layers, blocks, line
patterns and other resources share this range. The drawing root is a scope
with number 1. Graphics use the owning dimension's number and the part order.
Embedded text and table cell styles keep their own local addressing rules.

The returned document uses `IfccadIdAllocation::DrawingWide`. Allocate new
objects through the existing typed methods on `document.id_counters`.
Each reservation takes the highest next number across all domains and
advances all watermarks together. Reserving a layer, then a text style and
then an entity therefore yields three distinct numbers. Failed allocation
does not advance any watermark. Recomposition keeps the session policy.
Writing a UUID projection rejects reserved or repeated handles in this mode.

A native JSON or CBOR open retains `PerDomain` allocation. A document
first passed to the UUID writer can have overlapping native numbers and
keeps those bindings until reopened. The allocation policy is runtime-only.
Rust callers constructing `IfccadIdCounters` with every field specified
must also supply `allocation: Default::default()` for native drawings.

The UUID writer orders composed records by persistent path to keep snapshots
stable across renumbering. This leaves fragment precedence, draw order and
attribute order intact. The UUID formats omit local numbers and counters. A save
and recompose use the live bindings for strict readback so the caller can
keep editing the same native drawing. A fresh open can assign different
numbers after deletion or another writing session. Rebuild any
OpenCadDocument handle map from the reopened drawing. Compare UUIDs and
child keys across sessions. A UUID suffix alone is never a local handle.

### Drawing references in tables

The [table mapping](../../src/ifccad/experimental/tables.rs) translates
numeric CAD links to UUIDs using the same domain-specific bindings as
other entities. A grid's `styleId` references the table style. A cell,
row or column's `styleId` is a local cell style number. A cell value of
kind `object` references an entity. Literal text and numeric cell values
stay unchanged. The reader rejects missing targets, wrong target domains
and old integer references to drawing objects.

The pinned Document adapter can still issue fresh IDs for text styles
and INSERT attributes on repeated exports. Drawing-wide allocation prevents
cross-domain collisions but cannot restore an upstream binding that was lost. Each saved graph resolves its own style links even after
renumbering. Reusing the same style UUID across consecutive exports when
the upstream handle mapping changes requires preserving that resource
mapping at the Document boundary. The reader does not infer a match by
style name or appearance.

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
    "ifccad::drawOrder": ["72586f67-240b-8aed-b273-000000000003"]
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
`ifccad::drawOrder` list, including an empty array when applicable.
Block attribute records use a separate `ifccad::attributeOrder`.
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
concurrent merge.
Regenerate earlier experimental files with the new writer.

## Inherited occurrences in the separate composition test

The [Python fixture](../../legacy/experiments/ifcx-blocks/check_slots.py)
also assigns keys to previously named roles such as embedded MText. It rewrites
override paths before changing the children. The [composer test](../../legacy/experiments/ifcx-blocks/compose_slots.ts)
uses the pinned buildingSMART implementation from the variant F check.

An instance inherits the same keys as its definition. A local change to
`children[key]` selects a different circle only in that instance. The inherited
order remains valid and a change to the definition's order still reaches both
instances, in either layer order. The key alone cannot identify an occurrence.
The instance path supplies that context.

When CODE is replaced with another CODE of height 7, the existing override
still supplies A-01. Changing the tag to OTHER under that key also carries
A-01 over. The example CAD check catches that unintended transfer and an
orphan override after deletion. The Rust adapter checks the target block, ATTDEF role and nonconstant flag.
Tags may legitimately differ after edits without ATTSYNC. Replacing arbitrary
inherited geometry on one instance remains a separate composer experiment.
The single-owner constraint above applies to the native CAD projection.
It does not prevent repeated inherited appearances of a definition member.

```sh
python legacy/experiments/ifcx-blocks/check_slots.py out-slots --ifc5 /path/to/IFC5-development
```

## Block inheritance and attribute overrides

An occurrence authors `inherits.block` pointing directly to a block UUID.
Only the definition owns the geometry and its complete draw order. A nested
occurrence uses exactly the same rule. After composing same-path fragments,
`block_definition(instance)` returns that direct source and
`inherited_members(instance)` returns the ordered member UUIDs. The adapter
retains these links independently of the resolved CAD projection.

Example with abbreviated UUIDs and irrelevant attributes omitted

```json
[
  { "path":"D", "children":{"k1":"line","k2":"A"},
    "attributes":{"ifccad::blockDefinition":{"basePoint":[7,9,0]},
                  "ifccad::drawOrder":["k1","k2"]} },
  { "path":"A", "attributes":{"ifccad::attributeDefinition":{"prompt":"Code"},
    "ifccad::attribute::tag":"CODE","ifccad::text::height":2.5,
    "ifccad::text":{"layout":{"kind":"anchored"}},
    "ifccad::text::content":[{"text":"Default"}] } },
  { "path":"I", "inherits":{"block":"D"},
    "attributes":{"ifccad::attributeOrder":["k2"],
      "usd::xformop":{"transform":[[1,0,0,0],[0,1,0,0],[0,0,1,0],[40,180,0,1]]}} },
  { "path":"I/k2", "attributes":{"ifccad::attribute::detachedIdentity":{"path":"V","childKey":"oldKey"},
    "ifccad::text::height":3,
    "ifccad::blockAttribute":{"fieldLength":16},
    "ifccad::text":{"layout":{"kind":"anchored"}},
    "ifccad::text::content":[{"text":"A-01"}] } }
]
```

Here the tag follows A and the height stays 3. `attribute_path(V)` is
`I/k2`. The pair reserves V and its slot for detaching the attribute.
An embedded MText has its own node and child key on the template.
The instance authors its concrete runs and presentation at
`I/k2/mTextKey`. Attribute order covers the actual values, including
detached children. Missing values are never synthesized. An unbound value,
a constant target or an ambiguous association cannot establish a unique
override. Preserve those values as ordinary INSERT children.

On initial CAD import all available presentation values are pinned, even
when they equal the template. An explicit ATTDEF link is required for
inheritance. A tag, sequence number or matching style is insufficient.
On a bound path remove a presentation opinion to follow the definition.
This applies independently to tag, layer, style, text layout fields,
visibility, lock, each appearance property, text effects and placement. Keep prompt,
concrete runs, stored fields and annotation records separate. The context
retains missing opinions across saves. Editing a resolved value authors
a new override. After a definition edit in Rust, call
`context.recompose(&mut drawing)?` before saving. The operation updates
the materialized values and context together or leaves both unchanged.
It does not run ATTSYNC. A save still checks exact native readback.
Two values referencing the same ATTDEF both stay detached from its
override path and retain their original explicit CAD links. An empty
`ifccad::mText::wrapping` group explicitly pins MText with no width limit.

`usd::xformop.transform` is a row-vector affine matrix. Direct members
subtract the block base once. An outer ATTRIB is local to the INSERT and
embedded MText is local to the outer text. Nested drawing records retain
their own frame scope. Omitted matrices imply identity except where a
template supplies the default. Explicit identity can mask that default.
Signed CAD scale and rotation factors must reproduce the matrix. Sparse
roundoff corrections record only differing coordinates and apply only
on an exact match to the projected floating-point component. The strict
native reader checks the recovered drawing on every save.

Resetting an orthogonal planar TEXT placement can require changes to
height, width factor, rotation and mirror flags. A shear, arbitrary 3D
distortion or non-rigid MText reset is rejected. Imported explicit outer
and embedded frames remain independent under a mirrored or scaled INSERT.
The [Document adapter](../architecture/explorer-document-route.md) runs
before this storage step. If a physical CAD reader supplies no explicit
ATTDEF handle the value stays detached. Unsupported active MText can be
omitted with diagnostics upstream. The Rust adapter cannot recover it.

### Implicit placement

For ordinary geometry the payload determines how to read an omitted
`usd::xformop`. A circle at the local origin in the XY plane needs only
its radius. An ellipse in the same frame keeps both radii. For example,
the geometry portion of a node may be as small as

```json
{
  "attributes": {
    "ifccad::geom::circle": { "radius": 10 }
  }
}
```

Entity identity and layer are omitted here for clarity. On return to
the native model the adapter reconstructs the required local identity
frame. Direct XYZ lines, spatial polylines and splines do not acquire a
native placement. At a nonzero block base their authored translation
must cancel that base exactly. The reader rejects missing or altered
corrections. In a nested placement, plane or UCS frame field the empty
object denotes identity. An explicit identity matrix remains meaningful
on an override that would otherwise inherit another frame.

### Shared text roles

Ordinary labels, graphics parts, attribute definitions and instance values
use the same `ifccad::text` or `ifccad::mText` component. The branch splits
the native text object at IFCX composition boundaries. Each opinion replaces
one complete component. No recursive merge of arbitrary JSON objects is
needed. The old nested text inside an attribute and the separate embedded
record marker are gone.

| Component | Purpose |
| --- | --- |
| `ifccad::text` | Layout kind and applicable length. |
| `ifccad::text::content` | Decorated literal runs. ATTDEF supplies the default and ATTRIB supplies its own value. |
| `ifccad::mText` | Multiline layout, character and paragraph defaults, columns and background. |
| `ifccad::mText::content` | Paragraphs with their runs and inline formatting, including on an embedded child. |
| `ifccad::text::style`, `ifccad::text::height` | Shared style reference and height, where the layout defines height. |
| `ifccad::text::horizontal`, `vertical`, `widthFactor` | Independent single-line layout components that follow definitions of the same layout kind. |
| `ifccad::text::rotation`, `backward`, `upsideDown` | Independent local orientation and mirror settings shared by both text kinds. |
| `ifccad::text::obliqueAngle`, `thickness` | Independent single-line slant and extrusion thickness. |
| `ifccad::mText::attachment`, `wrapping` | Multiline attachment and optional width. |
| `ifccad::attribute::tag`, `lockPosition`, `invisible` | Attribute-specific fields. The ATTDEF prompt and other flags stay on their original records. |

For instance, an override may supply the following text components while
leaving the height to the definition. Other components are omitted here.

```json
{
  "path": "I/k2",
  "attributes": {
    "ifccad::text": { "layout": { "kind": "anchored" } },
    "ifccad::text::content": [{ "text": "B-12" }],
    "ifccad::text::widthFactor": 0.9
  }
}
```

Changing the definition's height now changes the effective height of B-12
without changing its content or width factor. On import from native CAD the
writer pins even equal values until an opinion is explicitly removed.

A later fragment on the same path can change the local rotation alone.

```json
{
  "path": "I/k2",
  "attributes": { "ifccad::text::rotation": 0.25 }
}
```

Rotation in radians and character mirroring act inside the text plane.
`usd::xformop` places that plane and composes with the block transform.
Combining them in one matrix would couple placement overrides to glyph
orientation and lose the distinction between two mirror flags and a half
turn. Explicit zero and false can override a nonzero rotation or a mirrored
template. Import restores these opinions even when native encoding omits defaults.
The existing restrictions on flattening non-rigid frames still apply.

Under the default composition policy each later entry replaces just the
named components. Omission in a later fragment leaves the previous entry
in force. To follow the template, remove the override from the authored
record. A content edit replaces the entire run or paragraph array, with
no element-wise merge. Concrete instance content remains mandatory.
The writer still writes a complete snapshot.

### Entity and layer properties

The draft uses eight entity keys and twelve layer keys. A layer has its own
UUID. An entity references it through `ifccad::entity::layer`. Moving a line
to a different CAD layer changes that reference. Its owner, child key and
position in the owner's draw order are independent of this reference.

| Prefix | Independent components |
| --- | --- |
| `ifccad::entity::` | `layer`, `visible`, `linePatternScale`, `plotStyle`, `color`, `opacity`, `linePattern`, `lineWeight` |
| `ifccad::layer::` | `name`, `description`, `visible`, `frozen`, `locked`, `plottable`, `frozenInNewViewports`, `plotStyle`, `color`, `opacity`, `linePattern`, `lineWeight` |

The [presentation tests](../../tests/support/experimental_presentation.rs)
emit these two nodes with fresh UUIDs. The line uses the color of the
Fundering layer and specifies its own line weight in millimetres. The
line pattern UUID references a resource elsewhere in the drawing.

```json
[
  {
    "path": "b88434e4-f605-86f3-9e42-0cb00000000c",
    "attributes": {
      "ifccad::layer::color": {"rgb": [40, 100, 180]},
      "ifccad::layer::linePattern": "b88434e4-f605-86f3-9e42-0cb00000000a",
      "ifccad::layer::lineWeight": 0.25,
      "ifccad::layer::locked": true,
      "ifccad::layer::name": "Fundering"
    }
  },
  {
    "path": "b88434e4-f605-86f3-9e42-0cb000000021",
    "attributes": {
      "ifccad::entity::layer": "b88434e4-f605-86f3-9e42-0cb00000000c",
      "ifccad::entity::lineWeight": {"mode": "Explicit", "value": 0.5},
      "ifccad::geom::lineSegment": {"end": [12.5, -175], "start": [0, -175]}
    }
  }
]
```

A later contribution to the layer can replace its color alone.

```json
{
  "path": "b88434e4-f605-86f3-9e42-0cb00000000c",
  "attributes": { "ifccad::layer::color": { "rgb": [20, 140, 80] } }
}
```

Each entity appearance property is an atomic choice. `Explicit` carries a
value, while `ByLayer` and `ByBlock` take no value. A color is either
`{"kind":"Foreground"}` or RGB with optional indexed or named metadata.
Layer line patterns and explicit entity line patterns reference UUIDs.
Native validation checks these choices and reference targets. Plot style
kind and name also stay together. The grouped native records are reconstructed
only at the CAD boundary. The reader rejects mixing them with split keys.

Ordinary CAD entities omit default visibility (true), scale (1) and ByLayer
properties. Layers omit default opacity (1) and default switches. Visible
and plottable default to true. Locked, frozen and frozenInNewViewports
default to false. On attribute definitions, values and embedded MText the
writer pins default presentation on CAD import. An absent opinion on a
bound value follows the corresponding definition property. Explicit
`ByLayer` keeps using the entity's CAD layer even if the definition later
sets an explicit color. Embedded MText has no plot style assignment.
Visibility and the CAD attribute's invisible flag remain separate.

The layer reference does not add a child or an inheritance link. Geometry,
hatch and dimension records retain their existing component boundaries.

### Attribute identities and placement fidelity

`ifccad::attribute::detachedIdentity` carries both UUIDs as one opinion.
`ifccad::transform::factors` keeps the decomposition of signed scales
and rotation. Each item in `ifccad::transform::roundoff` has an `index`,
a `computed` value and the `original` coordinate. Only a bitwise match of
the recomputed component permits a correction. Regenerate earlier private
snapshots from the native drawing. Neither encoding uses bridge attributes.

## Compact Rust snapshots

The [binary adapter](../../src/ifccad/experimental/compact.rs) stores the
same authored identities, child relationships and component values as the
experimental JSON writer. Both writers use the same context. To switch
encodings, retain the context returned by `UuidContext::load`.

```rust
use ifccad::experimental::{CompactCompression, UuidContext};

let mut context = UuidContext::default();
let bytes = context.encode_compact(&drawing, CompactCompression::None)?;
let (mut reopened, mut drawing) = UuidContext::load(&bytes, Default::default())?;
drawing.model.entities.reverse();
let json = reopened.encode(&drawing)?;
```

With the existing `ifccad-cbor-zstd` feature, use
`CompactCompression::Zstd` for level 3 compression. Both modes support
`encode_compact_replacing` and strict readback before publishing a new
context. A reader built without Zstd rejects compressed snapshots.
Released JSON, CBOR and Zstd readers and identifiers are unchanged.

### Physical layout, experimental revision 7

* The eight bytes `IFCSLOT\x07` are followed by compression mode 0 (plain)
  or 1 (Zstd). The first frame holds a binary index. A frame for each
  component type follows in dictionary order. Each frame has a four-byte
  little-endian stored length. Compressed frames have their own checksum.
* The index is a CBOR sequence. It contains the JSON header and imports as separate byte strings, node
  count, direct UUID count, edge count, concatenated 12-byte prefixes and
  the identity stream (direct UUIDs followed by authored edge keys).
  Each remaining node has a sparse address record with node ordinal,
  root ordinal, depth and one or two key ordinals. Next come a count and
  pairs of occurrence and definition ordinals, followed by type count,
  type names and one record per node. Counts are independent because
  overrides and inheritance add no ownership edges. Inline schemas are empty.
* The [identity codec](../../src/ifccad/experimental/compact/ids.rs) splits
  the UUID bits losslessly. Each prefix has an independent previous counter,
  initially zero. With multiple prefixes, write the zero-based prefix index
  before each signed counter difference. Use unsigned LEB128 for indices and
  ZigZag followed by unsigned LEB128 for differences. Keep the full u32 range,
  even for foreign UUIDs with a zero suffix. Moving an entry or changing
  dictionary order cannot redefine an identity.
* Each record contains a child count, target ordinal differences starting
  from zero per parent, component count, and pairs of type index and signed
  row difference. Reset the previous row per type at every 128th node,
  starting at node zero. The first row of each type in a group is absolute.
  Each stored row is used exactly once. Numeric references are snapshot-local.
  Reconstruct draw order from the keys in record order. Attribute order is
  a component because it may mix detached and inherited keys.
* Each [component table](../../src/ifccad/experimental/compact/values.rs)
  is a definite-length CBOR array. Intern exact paths and edge keys as
  four-byte big-endian ordinals in CBOR byte strings. Expand them back to
  strings before interpreting CAD semantics. Text that happens to equal a
  UUID retains its original content. Other strings remain CBOR text.
* Readers limit encoded and total decoded frame bytes to 512 MiB each,
  component nesting to 96 levels below the root and type names to 1024 bytes.
  These limits do not bound total heap usage. The current reader materializes
  a complete snapshot. A future random access layout should align index
  restart groups with independently decodable frames and reset every
  stateful stream there, including UUID counters.

The Rust envelope has its own revision and operates on the Rust CAD adapter.
The historical Foundation size probe used an earlier Python storage prototype
with different framing and a variant F projection. Its sizes cannot be quoted
as measurements of this implementation. This stage preserves complete
snapshots only, without change logs or source layer history.

## Saved dimension graphics

The adapter now accepts the dimension graphics groups and parts present in
Foundation. The dimension owns its group through an independent key. The
group's draw order preserves part order, including empty groups. Its native
ID and those of the parts record the owning entity ID. The native adapter
rebuilds the positional part paths from the order. The original CAD model
provides no part handles. Editing or regenerating the native list in place
therefore treats a part position as the same object. Consumers cannot infer
semantic continuity of individual regenerated graphics across such edits.

## Scope and tests

The production native reader checks the recovered document, including on write.
The released entry points and file identifiers remain unchanged. The adapter
works on a fresh CAD projection and does not retain source fragment history.
Its reference mapping is scoped to the exercised CAD fields. Unsupported
node domains, including table graphics,
fail explicitly. This is a correctness experiment with in-memory JSON
materialization. It makes no size or performance claim.

The [core tests](../../tests/experimental_identity.rs) use the nested block
fixture and the attribute gallery. The [Document test](../../crates/viewer/tests/experimental_uuid_document.rs)
calls the pinned Document API directly from the workspace package that owns
the dependency. It uses `import_ifccad_preserving` and
`export_ifccad_preserving`. The Document context links handles to numeric
entity IDs. The IFCCAD context links those IDs to UUIDs. Opening the saved
graph reconstructs the latter and importing its CAD document reconstructs
the former. A separate gallery test imports AC1032 DWG and DXF through
Document and checks the concrete records in both snapshots. This does not
qualify the OCS UI, Explorer or identity preservation after a fresh CAD import.

```sh
cargo test -p ifccad --locked --lib experimental::
cargo test -p ifccad --locked --test experimental_identity
cargo test -p viewer --locked --test experimental_uuid_document
```

For the external Foundation regression, set `IFCCAD_FOUNDATION_JSON` to
the qualified Foundation 0.15 JSON file. The test only checks correctness.

```sh
cargo test --workspace --locked --test experimental_identity -- compact_foundation_strict_readback --ignored
```

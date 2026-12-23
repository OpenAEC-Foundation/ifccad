# Archived IFCX block inheritance experiments

These Python and TypeScript prototypes record the design steps leading to
the [Rust UUID adapter](../../../docs/experiments/uuid-drawing-context.md).
Run the historical commands from the repository root with the indicated
fixture and upstream revisions. The prototypes are outside the Rust build.

Start with [the UUID composition check](composition.md). It combines the flat
variant F below with stable child keys and explicit draw order. It runs
separately from the released reader and writer.

The earlier adapters are the reversible steps used to construct that graph.
Variant A's optional review files are generated locally. `markers.ifcx`
contains three inserts from the [entity catalogue](../../../examples/ifccad/entities.ifcx)
in a reduced drawing with its own view. `nested.ifcx` projects the
[nested block fixture](../../../tests/fixtures/ifccad/hello-nested-blocks.ifcx).

These are experimental IFCX alpha graphs. Use a text editor or the composition
check below. The native reader rejects the new roles with IFCCAD-WIRE-004.
Restore variant A through [blocks.py](blocks.py) for ordinary IFCCAD 0.15 inspection.
The experiment changes no released schema, Rust API, CBOR mapping or default
save route. Variants A to F retain the source profileVersion and native import.
The UUID projection keeps native counters and profileVersion in the adapter.

## Variant F · Identify instances by inherits.block

[flat.py](flat.py) now writes F. The only change to E's serialized data is
the removal of ifccad::experiment::insert and its schema declaration.
occurrences() indexes authored paths and their direct block targets before
composition. An occurrence inherits via the reserved block key from a node
declaring ifccad::blockDefinition. Other inheritance keys alone do not mark
an occurrence. The adapter still supports only the bounded CAD graphs below.
A placement needs a CAD entity and a local USD frame. The adapter rejects
dangling or non-definition targets, conflicting roles and obsolete markers.

The composed instance also contains its definition's metadata. Resolve its
source ID against the pre-composition index, including for nested references.
[compose_live.ts](compose_live.ts) checks this with the pinned composer.
D's marker survives only on a private conversion copy for the older adapter.
It is absent in both stored F files and their composed nodes. F supersedes
E in the flat adapter. Use the reproduction commands below on a fresh folder.

On 18 December 2026 all 17 composition cases and eight strictly reopened
AC1032 files passed with unchanged compared CAD records versus E. The
instance-to-block relationship survived. Explicit ATTRIB-to-ATTDEF links,
fallback text and field format limitations remained as recorded for E.
After reimport, unbound values are still separate extra children. Neither
tag matching nor equality of values is evidence of inheritance.

## Variant E · Inherit the block definition directly

[flat.py](flat.py) projects and restores a single definition per block. The
serialized graph has no separate prototype, wrapper group or prototype
reference. It uses D in memory at the boundary with the existing CAD adapter.
The same reset and sync operations accept the shorter paths.

```text
d1_block_1                        ifccad::blockDefinition
  d1_e170                         polyline
  d1_e171                         circle
  d1_e172                         CODE
  d1_e173                         NOTE
    MText                         default text
d1_e78                            inherits.block = d1_block_1, usd::xformop
d1_e78/d1_e172                    CODE overrides
d1_e78/d1_e173                    NOTE overrides
d1_e78/d1_e173/MText              concrete multiline runs and overrides
```

The composer also inherits the block metadata. E used an explicit insert
attribute to recognize an occurrence. F uses the source inheritance index. Its inherited blockDefinition
describes the source. Keep the drawing's definition library out of layout
rendering. Only unbound or ambiguous CAD values use extra INSERT children.
They do not replace the inherited geometry or bind by matching a tag.

Member coordinates are relative to the definition base. The adapter subtracts
the base once from direct member frame origins or XYZ line endpoints, and
from explicitly placed outer values. Nested occurrence origins are members
of their owning definition. Inherited placements and embedded MText need no
extra shift. Restore reverses these conversions. A change to basePoint alone
thus changes the CAD coordinate reference while preserving the local shape.
No second base correction is applied during traversal. Unsupported nonzero
base geometry and irreversibly rounded coordinates are rejected within the
tested domain. A synthetic 2^54 base demonstrates why combining the base and
insertion into a single translation could lose a one-unit offset.

### Reproduce the current flat adapter (F)

Use the viewer and pinned IFCX implementation described below. CONTROL is the
original exchange.py output directory containing attributes/control (the
direct, unchanged native source route). The check verifies the source,
stored file hashes and readback results. Use the shared runner for finite CAD
batches on coordinated Windows hosts.

```sh
python -B legacy/experiments/ifcx-blocks/check_flat.py NEW_FOLDER --viewer VIEWER
python -B legacy/experiments/ifcx-blocks/check_flat.py NEW_FOLDER --viewer VIEWER --ifc5 IFC5_CHECKOUT --control CONTROL
python -B legacy/experiments/ifcx-blocks/flat.py restore NEW_FOLDER/edited/flat.ifcx restored.ifcx --viewer VIEWER
```

On 18 December 2026 the 17 upstream compositions and eight physical AC1032
returns passed. The three marker pairs matched D's controlled records. Each
retained all 12 active values and 18 anchor positions. The same 12 explicit
bindings were lost and six fallback strings followed active MText per file.
A second definition edit to 6 still affected A, C, D and E in the original
edited graph and none of the six after CAD reimport. The additional nested
attribute pair (base 7,9,0) retained 32 active values and nine definitions,
with maximum error 1.43e-14 over 51 anchors. The controlled records matched
the direct native route including the same 32 lost bindings, fallback and
field format changes. The scaled MText export limitation and explicit
keep_multiline_frames option from D still apply. These are semantic checks
without external schema resolution, external rendering or editor integration.

## Variant D · Live per-property inheritance

[live.py](live.py) uses C's Body and stable definition IDs. The definition
and the value retain distinct experiment attributes for the prompt, default,
concrete content and fields. Each inheritable property has its own IFCX key.
For example, absence of ifccad::experiment::height on d1_e78/Body/d1_e172
follows the definition, whereas a stored height pins it even when the numbers
match. The attributes called effects and appearance are atomic groups.
The active MText runs override the inherited MText child at its own path.
Transforms follow the same replacement rule as the other attributes.

This is an experimental, anchored-text snapshot adapter. External imports
are materialized conservatively by project(), including equal-valued
overrides. For authored values, omit the shared properties to inherit them.
The gallery authors them with reset(graph, path, properties), which edits
one value in place. Omitting properties resets all supported properties.
sync(graph, block, properties) returns a new graph, removing shared
overrides only on values with explicit bindings in that block. Neither
operation deletes concrete text, fields, IDs or order. They do not create
missing values or guess lost bindings. No editor or AutoCAD command runs.

restore() resolves missing properties on a copy when exporting via C.
A rigid text frame composes as usual. For planar orthogonal reflected or
scaled inherited single-line text with no local text rotation or oblique
angle, the adapter factors both signed basis vectors into height, width
factor, rotation and mirror flags. It refuses unsupported shear and 3D
cases. Scaled or mirrored inherited multiline frames cannot be faithfully
expressed by this adapter. Full sync composes in IFCX, and was also
restored on a rigid gallery. The physical synced sample deliberately uses
keep_multiline_frames=True to retain the independent outer and embedded
NOTE frames while synchronizing their other shared properties. It also
resets CODE placement. No geometry is silently approximated.

### Reproduce variant D

Run [check_live.py](check_live.py) with the same viewer and pinned IFCX
implementation as below. The first call creates the physical files once.
The second reads those files, reopens the native results strictly and runs
[compose_live.ts](compose_live.ts). Use the shared runner on coordinated
Windows hosts.

```sh
python -B legacy/experiments/ifcx-blocks/check_live.py NEW_FOLDER --viewer VIEWER
python -B legacy/experiments/ifcx-blocks/check_live.py NEW_FOLDER --viewer VIEWER --ifc5 IFC5_CHECKOUT
python -B legacy/experiments/ifcx-blocks/live.py restore NEW_FOLDER/edited/live.ifcx restored.ifcx --viewer VIEWER
```

On 18 December 2026 all 11 composition cases and six AC1032 physical
returns passed. Heights are local before placement. A inherits, B pins
the original 2.5, C resets a 4.0 override and F pins 4.0.

| Stage | A | B | C | D | E | F |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Before | 2.5 | 2.5 | 4 | 2.5 | 2.5 | 4 |
| Edited | 3.5 | 2.5 | 3.5 | 3.5 | 3.5 | 4 |
| Edited, then set definition to 6 | 6 | 2.5 | 6 | 6 | 6 | 4 |
| Edited, then CAD return, then set definition to 6 | 3.5 | 2.5 | 3.5 | 3.5 | 3.5 | 4 |
| Synced from edited | 3.5 | 3.5 | 3.5 | 3.5 | 3.5 | 3.5 |

After sync, D to F export CODE height 2.275 because Y scale is 0.65.
Both formats retained all 12 active values and 18 anchor positions per
file. All 12 explicit definition bindings disappeared and six fallback
strings followed active MText. No further differences were found in the
compared CAD records (absolute tolerance 1e-10). No external rendering or
full upstream schema resolution is claimed. The previous attribute gallery
and catalogue were separately checked for lossless snapshot import/restore.

## Variant C · Direct ATTDEF paths and USD frames

[direct.py](direct.py) uses B as an in-memory adapter to the native profile.
The serialized graph omits the Attributes group, template property and slots.
All Body children use stable entity IDs. The experimental drawIndex records
the original position in the definition, independent of JSON member order.
The separate order property preserves ATTRIB order within the INSERT.

```text
d1_e78  inherits prototype_d1_block_1              INSERT transform
                └─ Body                           shared base translation if needed
                   ├─ d1_e170                     polyline
                   ├─ d1_e171                     circle
                   ├─ d1_e172                     ATTDEF CODE, default M-00
                   └─ d1_e173                     ATTDEF NOTE
                      └─ MText                    default_d1_e173

d1_e78/Body/d1_e172                               ATTRIB F-01, local transform
d1_e78/Body/d1_e173                               ATTRIB Fallback F, local transform
  MText                                           embedded_d1_e80, local transform
```

The composer retains attributeDefinition and adds blockAttribute to the
same node. The latter is the active value. Its own entity properties and
usd::xformop replace the inherited layer and frame. The ATTDEF frame is
never multiplied into that override. A concrete MText child replaces the
default, and a null child suppresses an inherited multiline default for
a plain value. A variable ATTDEF without a value remains a definition.
Constant definitions keep their authored placement. Missing or ambiguous
bindings use extra children on the occurrence's Body. Matching by tag is
unsafe, including after a rename. These CAD display rules need a consumer
that understands the experimental roles.

For row vectors the anchor in the enclosing frame is local × Body × INSERT.
Body translates by minus the block base only when needed. The adapter adds
the base to B's local origins and removes it on restore. MText stays
relative to the outer text. Every origin/X/Y frame in the checked cases is
converted. Direct frames, XREFs, leader text, saved graphics and ATTDEF
MText use node attributes. Alternate annotation transforms, clip frames
and the multileader presentation plane use scoped USD matrix records
inside their own CAD data. Those records do not contribute additional
scene transforms. Plot mapping and dimension text layout remain CAD data.
Unsupported coordinate frames fail the projection. Refer also to
[issue 37](https://github.com/OpenAEC-Foundation/ifccad/issues/37) and
[issue 11](https://github.com/OpenAEC-Foundation/ifccad/issues/11).

### Reproduce variant C

Use the viewer and pinned IFCX implementation described below. Keep the
output directory distinct from B. Use the shared runner for finite CAD
batches on coordinated Windows hosts.

```sh
python -B legacy/experiments/ifcx-blocks/exchange.py --direct --viewer VIEWER NEW_FOLDER
python -B legacy/experiments/ifcx-blocks/check_exchange.py NEW_FOLDER --direct --viewer VIEWER --ifc5 IFC5_CHECKOUT --report NEW_FOLDER/comparison.json
python -B legacy/experiments/ifcx-blocks/direct.py project examples/ifccad/attributes.ifcx direct.ifcx --viewer VIEWER
python -B legacy/experiments/ifcx-blocks/direct.py restore direct.ifcx native.ifcx --viewer VIEWER
```

On 18 December 2026 the 13 composition cases passed, including moved F,
a plain renamed NOTE with reversed data and Body order, nested references,
nonzero base and both pairs of CAD returns. Stretch, duplicate value order,
invalid Z, an override on a circle and duplicate draw index were rejected.
Native restore passed strict readback. The AC1032 DWG and DXF results
matched the control records, with the same loss inventory listed under B.
Per format 44 active values and 11 definitions survived, 44 explicit
bindings were lost. Maximum error over 72 anchor positions was 1.43e-14.
This tests composition without resolving external schemas. Visual rendering,
editing, arbitrary CAD inputs and deployment remain outside this experiment.

## Variant B · Transform on the INSERT

[instance.py](instance.py) reuses the first adapter for reference mapping,
native factorization, definition base points and validation. In this alternative,
each INSERT inherits one prototype and has no stored children. The prototype
supplies a shared Body and an Attributes group. A concrete override uses the
ATTDEF ID within the occurrence path. For example, the last gallery block uses
the following nodes.

```text
d1_e78                              inherits prototype_d1_block_1, usd::xformop
prototype_d1_block_1
  Body                               geometry and ordered ATTDEF records
  Attributes
    d1_e172                          template reference for CODE
    d1_e173                          template reference for NOTE
d1_e78/Attributes/d1_e172            concrete CODE and local usd::xformop
d1_e78/Attributes/d1_e173            outer NOTE and local usd::xformop
  MText                              independent frame relative to outer NOTE
```

The slots contain only references to nonconstant definitions. A missing value
does not synthesize default text. Concrete values keep an independent ID, order
and full authored payload. Values with no trustworthy binding use explicit
additional children on the occurrence's Attributes group. Duplicate bindings
retain their original reference on additional values. No tag matching, no
ATTSYNC and no automatic propagation of changed ATTDEF text are implied.

For row vectors, solve local × INSERT = stored frame in the enclosing CAD
scope. Local matrices can be reflected, scaled and nonorthogonal. Separate
native text rotation, mirror flags and layout remain properties of the text.
A nonzero definition base is removed on Body only. ATTRIB is already placed in
the INSERT owner's frame. Embedded MText uses its own frame relative to outer
Text. Combining both levels recovers the independent anchors. Restore rejects
a nonrepresentable frame rather than removing shear or averaging scales.
Stored annotation contexts are retained as CAD data. Alternative scale
presentations are not converted into local matrices or re-evaluated.

### Physical checks on 18 December 2026

[exchange.py](exchange.py) writes AC1032 DWG and ASCII DXF with the existing
viewer CLI identified below. Each CAD file is opened in another process and
the returned IFCCAD is strictly validated. Both drawings also follow a direct
native control route bypassing the experiment. [check_exchange.py](check_exchange.py)
compares the results by layout or block name, ordered INSERT and ordered child,
resolving style and layer names and the example's field target. This bounded
comparison uses 1e-10 absolute tolerance for numeric CAD fields. It compares
the selected records, not handles, rasterized glyphs or binary file bytes.

- The six markers cover identity, negative X, negative Y, (1.8, 0.65), the
  same scales rotated 32°, and (−1.8, 0.65) rotated 32°. B and C also exercise
  separate text mirror flags. D to F have explicit 0.12 rad text rotation.
  F is locked. The independent outer and embedded NOTE origins differ.
- The [existing gallery](../../../examples/ifccad/attributes.ifcx) covers another reflected
  rotation with unequal scales, nested ownership, Paper, fields, empty MText,
  flags, a renamed tag, a constant and annotation contexts.
- Per format, all 44 active values (including 14 with embedded MText) and
  11 definitions survived. All 72 tested anchor positions differed by at most
  1.43e-14 drawing units. Signed INSERT scales, rotation, text alignment and
  flags survived. The records showed no additional losses against the controls.
- Both formats lost the 44 explicit ATTDEF bindings. In both formats 14 outer
  fallback strings on values and two on definitions followed active MText,
  six embedded layers changed from Samples to 0, and ten separate field
  format scalars became empty. These differences also occurred in the controls.
  Layer loss did not receive a dedicated diagnostic in this run.
- [compose_instance.ts](compose_instance.ts) checks actual upstream composition,
  all value IDs, order, binding and composed frame placement against native
  records, including unbound CAD returns. Translating only the last INSERT by
  (5, −3) moved both attributes and the embedded MText with it. Invalid stretch
  and duplicate-order edits are rejected. No interactive editing, native
  production schema change, binary DXF or independent CAD application was tested.

### Reproduce variant B

Use the same prerequisites as below. The first command creates a new folder
and never overwrites an earlier run. The second reads its CAD results and
writes a new comparison report. Use the shared build runner for the local
exchange batch where required.

```sh
python -B legacy/experiments/ifcx-blocks/exchange.py --viewer VIEWER NEW_FOLDER
python -B legacy/experiments/ifcx-blocks/check_exchange.py NEW_FOLDER --viewer VIEWER --ifc5 IFC5_CHECKOUT --report NEW_FOLDER/comparison.json
python -B legacy/experiments/ifcx-blocks/instance.py project examples/ifccad/attributes.ifcx local.ifcx --viewer VIEWER
python -B legacy/experiments/ifcx-blocks/instance.py restore local.ifcx native.ifcx --viewer VIEWER
```

## Variant A · Transform on the body

### Follow one occurrence

Search for these paths in the marker example. Indented numbers are child
keys in the stored graph. The arrow shows the single inheritance target.

```text
d1_layout_1
  1  d1_e66                         INSERT, one draw position
     body  body_d1_e66              USD transform, annotation contexts
           inherits.block → prototype_d1_block_1
                              0  d1_e170     polyline
                              1  d1_e171     circle
                              2  d1_e172     ATTDEF CODE
                              3  d1_e173     ATTDEF NOTE
     0  d1_e67                      ATTRIB CODE, M-02
     1  d1_e68                      ATTRIB NOTE, Marker / Beta
```

The definition record d1_block_1 holds the name, units, base point and a
reference to its prototype. The prototype exists once and is reached through
inheritance. It has no blockDefinition role to leak into occurrences. The
registry therefore contributes no extra copy of the geometry at the origin.
An unused prototype would become an independent upstream root. This experiment
rejects unused definitions pending a library representation.

Each body inherits exactly one prototype. Numeric keys for attributes and
geometry live in separate maps. Per-occurrence overrides of the prototype
are excluded. Numbered keys carry order and may change after reordering.
Use source IDs and the chain of occurrence IDs for identity. Optional ATTRIB
bindings target ATTDEF IDs independently of tags. Constant definitions and
templates retain their existing [CAD semantics](../../../docs/block-attributes.md).

The body carries `usd::xformop` with a nested `transform` matrix as in
[Hello Wall](https://github.com/buildingSMART/IFC5-development/blob/1a63082a/examples/Hello%20Wall/hello-wall.ifcx).
Row vectors multiply on the left. Row four holds the insertion origin. In
d1_e66, (12, 0, 0) reaches (146, 565, 0) under scale 1.5 and rotation 90°.
The separate CODE anchor stays at (138, 568, 0). Outer occurrences transform
both branches. A CAD command moving an entire insert must update the body,
the independent text placements and any affected annotation presentations.

A nonzero base introduces a shared content child translating by minus the
base before applying the occurrence matrix. In nested.ifcx, e6 starts at
(2, 0, 0), content removes (2, 0, 0), and body_d1_e7 places it at (5, 0, 0)
before either outer body acts. This keeps the operations separate for a
reader evaluating points in that order. Premultiplying the matrices can
still lose precision, demonstrated by the 2^54 cancellation check.

For authored scale or rotation the body retains the CAD axes and supplied
factors. The matrix alone cannot identify the original factorization, even
for a mirror. Origin is stored only in the matrix for the base presentation.
The restore path regenerates the proposed graph and checks all derived values
exactly on the same runtime. Different math libraries may round differently.
Arbitrary matrix edits, inconsistent factors and extra overrides are outside
the accepted domain.

### Placement decision

The optional `--primitives` projection also replaces the direct O/X/Y placement
on ordinary leaf Point, Circle, Arc, Ellipse, EllipseArc and PlanarPolyline
entities. Z is derived from X cross Y. The existing drawing has no independent
source Z to recover. The catalogue exercises 47 such placements. CAD
text, embedded MText, graphics parts, dimensions, clipping, XREF and alternate
annotation presentations keep their own frame conventions. Direct XYZ entities
have no implicit placement to convert. Changing all these roles needs separate
rules for local coordinates, matrix domains and round trips. See
[issue 37](https://github.com/OpenAEC-Foundation/ifccad/issues/37) and
[issue 11](https://github.com/OpenAEC-Foundation/ifccad/issues/11).

### Reproduce

Run from the repository root with Python 3.11+, Node 24, a viewer CLI that
strictly reads 0.15 and a local IFC5-development checkout containing
1a63082ada967c683cfacee2005f8f749c8e1b79. The scripts use the standard library.
Output paths must be new.

```sh
python -B legacy/experiments/ifcx-blocks/check.py --viewer VIEWER --ifc5 IFC5_CHECKOUT --write-examples
python -B legacy/experiments/ifcx-blocks/blocks.py project examples/ifccad/entities.ifcx catalogue.ifcx --viewer VIEWER --primitives
python -B legacy/experiments/ifcx-blocks/blocks.py restore catalogue.ifcx restored.ifcx --viewer VIEWER
```

[check.py](check.py) reads pinned source files with git show, removes the
inter-module imports, checks the combined digest and runs [compose.ts](compose.ts)
with the upstream code. Passing a single dash for the checkout accepts that
same digest-checked source on stdin. The optional --write-examples flag
creates missing review examples after verification.

### Results on 18 December 2026

Base IFCCAD 1124e656, Python 3.14.7, Node 24.20.0. Existing viewer CLI SHA-256
`2DCB629907FC1A141209A751BC180A4C08C12582E4DCD85EC05C3AEB4559BE5F`.
The native reader checked all six source drawings and both restored variants
for each. Comparison preserves the source JSON values and IDs with empty
child maps normalized to omission.

| Input | Composed bodies | Concrete attributes |
| --- | ---: | ---: |
| Markers | 3 | 6 |
| Nested blocks | 4 | 0 |
| Paper layouts | 6 | 0 |
| Attribute gallery | 5 | 32 |
| Entity catalogue | 5 | 6 |
| House | 19 | 0 |

All twelve graphs produced one root and the expected expanded children.
A separate edited marker graph changed the prototype circle radius from 1.5
to 2 in all three occurrences. Only the second CODE changed to M-02B and
moved by 3. Its restored drawing also passed strict readback. The negative
cases cover a body override, inconsistent factors, an invalid prototype
target and double placement.

## Limits

This adapter is for the inspected single-drawing snapshots with unique
paths, a single native import and no local schemas. It maps CAD paths to
slashless names and remaps the reference fields exercised here. It does
not resolve arbitrary extensions, layer stacks or external references.
The slashless names target the pinned composer, whose root finder excludes
slashes. The older bracketed TypeSpec pattern remains unresolved.

The upstream test runs LoadIfcxFile with schema resolution disabled and
checks the three local declarations separately. It checks structure and
selected point calculations. No full import validation, generic rendering,
physical DWG/DXF exchange, interactive editor behavior or release readiness
is claimed.

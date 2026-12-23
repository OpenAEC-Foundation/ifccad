# Experimental IFCCAD profile 0.16.0

IFCCAD is an opt-in, standalone IFCX alpha experiment, independent of the OCDraw drawing contract. Generic IFCX content may coexist with these CAD nodes. A reader claiming this CAD profile must enforce the rules below after composing fragments for equal paths. Project-owned API and schema file names use IFCCAD. The underlying IFCX syntax, `.ifcx` serialization, `ifccad::` schema namespace and profile URI retain their meaning. Released historical conformance collections remain unchanged.

## Validation contract

The [drawing-defaults contract](../../docs/drawing-defaults.md) describes native
omission semantics shared with OCDraw. Missing line Z means +0, entity appearance
properties mean ByLayer, layer opacity means 1, and polyline closed means false.
Block rotation and scale may omit +0 and [1,1,1]. These physical defaults expand
after IFCX composition; the logical document retains complete values. Null,
unknown fields and malformed present values remain invalid. Placement/axis and
spatial-vertex requirements are unchanged. Existing fully expanded input remains
valid; older experimental readers can reject new compact output.

The ordinary IFCX module describes the available field shapes. IFCX has no
unions, so it lists the discriminator as an Enum and the fields of every variant
as optional. It omits a field whose type depends on the variant, such as the
`value` of a table cell. The normative
[profile rules](profile-rules-0.16.0.md) identify additional local-value, graph and
domain obligations for all current attribute families. The bundled offline reader
uses [JSON Schema supplements](supplemental-values-0.16.0.schema.json) at consumed
CAD attribute boundaries together with typed projection and shared domain validation.
No extra drawing import is required. Ordinary IFCX checks alone do not establish
full IFCCAD validity. Native record closure and absence/null rules are enforced consistently across
all current families. Historical inline module definitions are not accepted.
Generated validation diagnostics identify a rule and source/component location.

## Other IFCX content

An IFCX file can hold more than a drawing. The document therefore also carries,
after composition, everything the CAD profile does not define:

- header members other than `id`, `ifcxVersion`, `dataVersion`, `author` and `timestamp`;
- imports other than the CAD profile, in file order;
- `schemas` entries outside the `ifccad::` namespace;
- every node without an `ifccad::` attribute, complete;
- on CAD nodes, the attributes outside the `ifccad::` namespace, `inherits`, and
  children outside the CAD slots on ordinary drawables and their layouts or blocks.

A writer MUST write this content back. On a CAD node it is added to that node, the
same way same-path fragments compose. Content therefore follows an object by its
path. An editor that deletes an object also decides about the content at its path.
The content MUST NOT contain `ifccad::` attributes or schemas, the profile import
or the five header members above. A line has no CAD child slots, so a numeric child or a link to another
CAD node on a line is additional content. Layouts, block definitions and
INSERTs reserve numeric keys for ordered CAD children. The drawing's
resource links, leader graphs and graphics parts retain their own ownership
rules. A foreign link cannot replace a reserved CAD slot.
[IFCCAD-WIRE-006](profile-rules-0.16.0.md#ifccad-wire) states the rule.

## File and identity

Profile 0.14.0 extends the previously published external drawing sources and XREF Attach/Overlay relationships to
profile 0.11.0. See the [external-source contract](../../docs/external-sources.md)
and [source/XREF rules](profile-rules-0.16.0.md#external-drawing-sources-and-xref).
Profile 0.11.0 introduced external plot-style references and named assignments.
CTB and STB files are
external resources. The drawing stores the layout's selected resource and the
named plot-style assignments of layers and objects. See the
[source and assignment rules](profile-rules-0.16.0.md#external-plot-styles).

The file has IFCX `header`, `imports`, `schemas`, and `data`. `header.ifcxVersion` is `ifcx_alpha`. `header.dataVersion` belongs to the dataset. The drawing value's `profileVersion` is `0.16.0` and identifies this provisional CAD proof. This candidate uses a new identifier for its normative changes. It only adds to profile 0.15.0, so a reader also accepts a file with that `profileVersion` and import `urn:example:ifccad:0.15.0`; a writer writes `0.16.0`. The recommended drawing imports `urn:example:ifccad:0.16.0`, whose schema-only IFCX document is `ifccad-profile-0.16.0.ifcx`, and leaves drawing-local `schemas` empty. The `example` URN namespace is registered for documentation and experimentation; this identifier is intentionally temporary and must be replaced by an organization-controlled published URI before production exchange. The 2026.44.0 tag fixes profile 0.1.0 under its own URI; this candidate URI identifies the development successor. The strict reader resolves this one experimental URI from its bundled profile, without network access. Alternatively, a drawing may inline exactly matching definitions from that module's `schemas`; a missing import and missing local definitions fail. This is a bounded offline resolver, not general IFCX import resolution. Conditional requirements and cross-node constraints in this document exceed IFCX's per-attribute descriptions.

The complete path is a node identity. The profile uses `/cad/dN` for one drawing, `/cad/dN/layout/N` for Model and Paper layouts, `/cad/dN/layer/N` for layers, `/cad/dN/block/N` for block definitions, `/cad/dN/linePattern/N` for named pattern definitions, and `/cad/dN/eN` for drawable entities. Model and Paper layouts share one layout-ID domain. `N` is a canonical base-10 `uint64` with no sign or leading zero; entity IDs are unique within the drawing and are not repeated as attributes. USD-style angle brackets are not part of these paths. Path spelling is an experimental CAD convention, not a claim that IFCX requires UUIDs or these paths. References use the same complete path strings.

The JSON writer displays `path` first in each node, followed by `children` where present and then `attributes`. JSON member order does not affect node meaning; numeric child *keys* carry CAD draw order.

### Persistent allocation state

The drawing attribute requires `nextEntityId`, `nextLayerId`, `nextLayoutId`,
`nextBlockId` and `nextLinePatternId`. They are IFCX `Integer` values checked
as exact uint64 watermarks by the profile. Each must exceed every currently
present ID in its domain. Entities across Model, Paper and block contents
share the entity counter; Model and Paper layouts share the layout counter.
Layers, block definitions and patterns have independent domains. New empty
domains start at 1; existing canonical ID 0 remains valid. Drawing identity
is caller supplied; there is no drawing-ID counter.

Native reading/writing preserves supplied IDs and watermarks. Editing geometry,
renaming, reordering or changing ownership within the drawing preserves paths.
A copy is a new object and receives a new ID. Allocation advances with checked
arithmetic; deletion or an unused reservation never lowers the watermark.
The counter may equal `uint64::MAX`, but allocation then fails without mutation;
an object with that ID cannot satisfy a greater uint64 watermark. IDs are never
wrapped, compacted or silently reassigned. Exact integer persistence must not
pass through floating point, including above JavaScript's safe integer range.

These are CAD-profile rules, not an IFCX concurrent allocator. Validation is
performed on the final composed drawing. A later `ifccad::drawing` replaces
the whole attribute, so updates must supply the complete object; counters are
not merged by maximum. A snapshot can check current IDs but cannot prove that
a historically deleted ID was never reused or that a still-valid counter was
never lowered. Maintaining that history is an editor responsibility.

Missing counters fail the current strict experimental reader; they are not
inferred on load. Initializing an older file from current maxima cannot recover
deleted-ID history and needs an explicit allocation baseline. The experimental
URI/version 0.10.0 includes this state in its first published snapshot; earlier
unpublished allocation drafts have no compatibility promise.
DWG/DXF import initializes fresh allocation state and retains source associations
only through conversion mappings, without promising persistent native identity
through CAD serialization. See the [allocation design](../../docs/experiments/ifccad-id-management.md).

By default, multiple `data` fragments with the same path compose in file order. Their `children`, `inherits`, and `attributes` objects merge by key; for a repeated key, the later value replaces the entire earlier value, including a geometry or appearance attribute object. Other repeated node fields are replaced as whole values. A `null` inheritance value removes that key during composition, while a `null` child or attribute value remains a marker in the composed node. This matches the observed upstream flattening behavior; deletion during expanded graph loading and attribute deletion are not defined by this CAD profile. The reader also exposes a diagnostic `RejectConflicts` policy: it accepts disjoint and identical fragments but rejects differing repeated values, including on foreign IFCX nodes. That stricter option is a development check, not a claim that IFCX forbids overwrites. Duplicate JSON object keys within one object are errors under either policy. The reader validates CAD roles, references, geometry, and draw order on the final composed nodes under either policy. Unknown IFCX nodes and unknown non-CAD attributes are retained under the same selected composition rule. The CAD profile does not use `inherits` for blocks or appearance. A foreign IFCX node may refer to a CAD entity without acquiring ownership.

## Scope and order

### Tables

An `ifccad::table` entity owns one rectangular grid at its ordinary entity
placement. The attribute is a single composed value. Columns, rows and cell
contents retain their order. A cell may store values, block references and
field graphs. Values and display text have independent meaning.

Merge ranges use inclusive zero-based coordinates. The top-left cell is the
anchor. All underlying cells keep their values and explicit format. Merges
must be in bounds, cover more than one cell and be disjoint.

A drawing may own `ifccad::tableStyle`, `ifccad::tableDataLink` and
`ifccad::dataTable` resources. Each resource uses a separate drawing-local
allocation domain. A table style's template is an inline grid. Named cell
style IDs are local to the selected table style. Sparse overrides remain
present even when they match an inherited value. The Studio precedence for
content properties is cell, column, row, table base, shared style. Border
selection for each side uses cell, row, column, table base, shared style.
Content item overrides apply at the item itself.

Stored fields use owned records with typed child, object and cell-range
references. A cell range with no table ID targets the containing table.
Only field ownership must be acyclic. Stored expressions, cached values,
display text and data link records survive storage without evaluation.

The optional `children.graphics` link owns one `ifccad::tableGraphics`
group. Its contiguous numbered children are `ifccad::tableGraphicsPart`
nodes with typed geometry. They carry no independent entity identities or
owner draw-order entries. Blocks referenced by a part use ordinary drawing
block identities. Parts use display purpose. The editor controls when it
regenerates or invalidates a saved picture.

The drawing has named `children` referring to exactly one Model layout, zero or more Paper layouts, all layers, all line-pattern definitions (including unused ones), and all block definitions. Pattern membership is unordered; canonical typed collection order follows lexical paths, independently of element order. Layouts share the drawing's layers and block definitions. Layout child names identify membership, while required `tabIndex` values encode presentation order. Model has index 0; Paper indices are unique and contiguous from 1 through the number of Paper layouts. Reader and writer normalize Paper collections by tab index, independently of IDs. Reordering changes indices without changing identity or allocation watermarks. Paper names are nonblank and unique under Unicode 17 full case folding, including the implicit name `Model`, without trimming or normalization. Each layout and block definition uses `children` keys `"0"`, `"1"`, â€¦ as draw positions; keys must be canonical and contiguous from zero. Empty scopes are allowed. Values are paths to distinct drawable entities. Numeric order is authoritative independent of JSON member order. An entity is a numeric child of exactly one layout or block definition, and every `ifccad::entity` node has such an owner. Reordering changes child keys but not entity paths. Other named IFCX children may coexist but confer no CAD ownership. There is no separate draw-order or `scope` attribute. A block instance is one ordered entity in its owner's children; it references one definition by its `definition` field. All definition targets must resolve and the definition-reference graph must be acyclic, including unused definitions.

## Attributes

| Attribute | Required value / role |
| --- | --- |
| `ifccad::drawing` | `profileVersion`, `lengthUnit`, allocation watermarks; optional positive finite `linePatternScale` defaults to 1; optional `plotStyleMode` defaults colorDependent, alternatively named; optional closed `pointDisplay`; one drawing node |
| `ifccad::layout` | Model `kind`, tabIndex 0 or Paper kind/name/contiguous tabIndex; optional media, limits, limitsChecking (false), paperSpaceLinetypeScaling (true), complete plotSettings and bounds. Model forbids name; old paper/coordinate lengthUnit fields are rejected. |
| `ifccad::linePattern` | nonempty `name`, optional `description`, ordered signed-real `pattern` array; drawing-owned definition |
| `ifccad::layer` | `name`, direct concrete `appearance`; optional description and independent visible/frozen/locked/plottable/frozenInNewViewports state |
| `ifccad::blockDefinition` | `name`, `basePoint` XYZ, `insertionUnit`; description, anonymous, explodable and signed-uniform scaling policy |
| `ifccad::entity` | required resolvable drawing-local `layer`; missing native `appearance` or its properties mean ByLayer; optional positive finite `linePatternScale` defaults to 1; common `visible` defaults true |
| `ifccad::geom::lineSegment` | required `start` and `end`, each XY or XYZ with missing Z=+0; finite segment, unlike unbounded IFC4 `IfcLine` |
| `ifccad::geom::solid`, `ifccad::geom::trace` | four ordered local XY corners, optional signed thickness default +0, required placement; all finite topologies allowed |
| `ifccad::geom::point` | empty object plus required placement; its origin is the position and its axes retain presentation orientation |
| `ifccad::geom::planarPolyline` | at least two XY `vertices`, `closed`, optional outgoing `bulges` array plus placement; optional `linePatternGeneration` defaults to `perSegment`, alternatively `continuous` |
| `ifccad::geom::spatialPolyline` | at least two direct owning-scope XYZ vertices, closure and optional pattern generation; placement and bulges are forbidden |
| `ifccad::geom::circle` | positive finite `radius`, plus `ifccad::geom::placement` |
| `ifccad::geom::arc` | positive radius, finite radian `startParameter` and signed `sweepParameter`, plus placement |
| `ifccad::geom::ellipse` | positive `semiMajorRadius >= semiMinorRadius`, plus placement |
| `ifccad::geom::ellipseArc` | ellipse fields plus finite radian start and signed sweep, plus placement |
| `ifccad::geom::placement` | finite XYZ `origin`, `xAxis`, `yAxis`; valid orthonormal right-handed frame under the shared OCDraw geometric predicate |
| `ifccad::geom::mesh` | XYZ `vertices` in the owning scope and `faces` as lists of vertex indices; optional `subdivisionLevel` defaults to 0, optional `creases`; placement is forbidden |
| `ifccad::image` | `source` path of an image source, XYZ `origin` with `pixelX` and `pixelY` steps, `size` in pixels; optional clip and display settings; placement is forbidden |
| `ifccad::blockInstance` | definition path and transform with placement, finite rotation in radians, nonzero finite XYZ scale |
| `ifccad::viewport` | same-drawing Model reference, Paper frame, camera/view, render/display state, Paper clip and frozen-layer references; Paper ownership only |

Every owned drawable has `ifccad::entity` and exactly one supported drawable payload attribute. A viewport has no separate geometry or placement payload. Unsupported `ifccad::geom::*` payloads fail explicitly. An independently used `ifccad::geom::circle` on a non-CAD IFCX node is not thereby a CAD entity. Coordinates use a fixed right-handed local XYZ convention; there is no implicit world alignment. The 25 length-unit tokens match the current OCDraw registry. Model and block-definition coordinates, including definition base points, use the drawing's length unit. Paper layouts have independent numerical coordinate domains, without a physical
coordinate-unit declaration. Optional `media: {unit,width,height}` retains physical
registry dimensions or raster px; unitless media, partial/null/unknown fields and
nonpositive/nonfinite dimensions are invalid. Media are valid on Model and Paper,
including without plot settings, and never establish coordinate meaning or bounds.

Complete optional plotSettings has plotUnit (mm/in/px), page (printableArea,
rotation and name hints), area, mapping, output and options. A medium is required.
Printable rectangles have positive area inside the unrotated medium; physical
media pair with mm/in output and raster media with px. Fixed scale relates
coordinate length to output length without rewriting geometry or transforms.
Fit/absent/pixel output provides no fixed physical interpretation. Layout area
requires Paper with fixed/offset mapping; Limits requires Model and authored limits.
Paper-space linetype scaling is layout-local and independent of plot presence.
Unknown fields and removed spellings are rejected; no old-file synthesis is added.
See [layout output](../../docs/layout-output.md) for output choices and exchange limits.


A block definition's insertion unit records intent but does not silently scale coordinates. Transform evaluation subtracts the definition base point, applies stored scale and rotation, then applies placement. For a paper-owned instance, its scale maps drawing-coordinate numbers into paper-coordinate numbers; any unit conversion must be included explicitly. For example, the [paper-layout fixture](../../tests/fixtures/ifccad/hello-paper-layouts.ifcx) has centimetre model/block coordinates and an A3 sheet in millimetres, with a paper instance scale of `[10, 10, 10]`. A nested instance inside a definition stays in drawing units. Reading and writing never normalize or rewrite these transforms; present scope bounds require conservative transform evaluation for validation.

Definitions also retain `description` (default empty), `anonymous` (false),
`explodable` (true) and `uniformScaling` (false). When uniformScaling is true,
every referencing instance requires exactly equal signed X/Y/Z scale values:
`[-2,-2,-2]` is valid; `[-2,2,2]` is not. No epsilon, automatic scale repair or
explosion is performed. Name/anonymous intent is independent of native ownership
and IDs. CAD's reserved Model/Paper block names cannot be allocated as local
CAD definitions; a native name hint does not itself change a block's native role.

The local circle shape aims at the analytic meaning of IFC4 `IfcCircle`; the namespace remains local until an official IFCX geometry attribute has an exact roundtrip contract. A line segment is not equivalent to unbounded `IfcLine`; planar polyline bulges are supported; constant, per-vertex and classic default/override full widths use the shared closed widths value; fitted/spline segments remain outside this profile. The separate `placement` attribute can later be reused with a published geometry vocabulary if equivalent.

## Paper viewports

`ifccad::viewport` is an ordinary drawable with the drawing-wide entity identity,
layer and appearance. It belongs to one Paper layout; Model and block ownership
are invalid. Its required `model` path refers to the drawing's unique Model
layout, not a block definition or another Paper layout. Required fields are
`frame`, `view`, `renderMode`, `viewEnabled`, `viewLocked`, `paperClip`
and `layerOverrides`. Unknown fields at every nested level are rejected. Optional
fields are omitted when absent; explicit null is invalid. Composition replaces
the whole viewport attribute, including omitted optional fields, before validation.

`frame` has XY `center` and positive `width`/`height` in owning Paper coordinate
units. Center and dimensions are finite, and the exact rectangle enclosure must
remain inside the finite binary64 range. Physical media neither rescale nor bound
the frame. Unsized Paper layouts without a fixed physical output mapping remain valid.

`view` has XY DCS `center`, XYZ Model `target`, a target-to-camera XYZ `direction`,
positive `height`, finite `twist` in radians, `projection`, `frontClip`, and
`backClip`; `lensLengthMm` is optional. Center, target, direction and height use
Model units. Direction is preserved without normalization and its exact Euclidean
norm must be positive and within the finite binary64 range. Projection is
`Orthographic` or `Perspective`. Perspective requires positive finite lens length
in millimetres regardless of Model or Paper units; Orthographic permits an absent
or finite nonnegative dormant lens. No camera values are inferred from media.

Each depth clip has `mode` and optional finite signed `distance`. Modes are
`Disabled`, `AtCamera`, and `AtDistance`; back clipping disallows `AtCamera`.
`AtDistance` requires a distance measured from the target along the view direction,
in Model units. Dormant distances remain stored when disabled or when the front
plane is at the camera. If both planes are active, the back distance must be
strictly less than the front distance; `AtCamera` uses the direction norm.
No near-zero tolerance or implicit clamping is applied to these rules.

Render modes are `TwoDimensional`, `Wireframe`, `HiddenLine`,
`FlatShadedWithoutEdges`, `FlatShadedWithEdges`, `SmoothShadedWithoutEdges`, and
`SmoothShadedWithEdges`. Visibility of the Paper viewport entity, enabled Model
view and zoom locking are independent booleans. Storing these values does not
implement a viewport renderer or certify application-specific print appearance.

`paperClip` has required `enabled` and optional complete `boundary` entity path.
Enabled clipping requires a boundary. A stored boundary, including when disabled,
must exist in the same Paper owner, must not itself be a viewport, and may be
claimed by only one viewport. Dormant boundary geometry is otherwise unrestricted.
An active boundary is a Circle, full Ellipse or closed planar polyline with
straight/bulged segments. All-straight contours need three distinct XY vertices;
a contour with nondegenerate active arcs needs two, permitting two-semicircle contours.
Coincident segments with stored bulges do not lower that distinct-vertex requirement.
Signed zero does not distinguish vertices. Standalone arcs, elliptic arcs,
spatial polylines, points and block instances are not active clip families.
The whole represented curve must lie in Paper Z=0 inside the frame's finite
outward binary64 enclosure of center plus/minus half dimensions. Tangency is
allowed. Curved placements require origin and both axes' Z components exactly
zero; straight segments use exact placed endpoint checks. Valid rotated and
reflected placements, concave paths, self-intersections and zero signed area
are permitted without adding a new stored fill rule. Analytic curve extrema
are checked; an oversized conservative bounding box is not proof of escape.
No sampling, projection or conversion-tolerance epsilon substitutes for these
rules. Dormant references retain their independent ownership/exclusivity rules
without active shape/frame eligibility.

`layerOverrides` has one row per same-drawing layer path, with optional explicit
color, opacity, linePattern reference and lineWeight; frozen defaults false.
Every row must carry a freeze or appearance change. References must exist;
duplicate layers, unknown fields and explicit null optional values are invalid.
Native writing sorts rows by numeric uint64 layer ID without floating projection;
row order is not semantic. Viewport freeze does not override global layer freeze.
The former frozenLayers array is removed from the active provisional contract.

Optional `plotShadingOverride` is a mode string AsDisplayed, Wireframe, Hidden
or Rendered; absence has the AsDisplayed default. Render mode is separate.
Quality/custom DPI belongs only to layout plotsettings. Combined viewport
mode/quality objects are not accepted or silently migrated.

The [viewport example](../../tests/fixtures/ifccad/hello-viewports.ifcx) and
[candidate conformance cases](../../conformance/next/ifccad/README.md)
exercise strict reader/writer behavior. CAD conversion has separate coverage and
dependency boundaries documented by the companion converter.

## CAD appearance

Drawing-local optional `pointDisplay` uses the independent IFCCAD types
`IfccadPointDisplay`, `IfccadPointGlyph` and `IfccadPointSize`. The closed
wire value is `{form:{glyph,circle,square},size:{kind,...}}`: glyph is dot,
hidden, plus, cross or shortLine; circle and square are independent Booleans.
Size kind defaultFivePercent forbids a value, while absolute and viewportPercent
require a finite positive value. CAD PDSIZE zero retains its default-five-percent
meaning, separately from explicit negative-five-percent. Symbol form/size does
not change point geometry, ownership or geometric bounds. No physical unit is
assigned to view-relative sizes and no renderer is introduced.

Layer metadata independently retains optional `description`, `visible` and
`plottable` (both default true), and `frozen`, `locked` and
`frozenInNewViewports` (default false). Unknown fields and explicit nulls are
invalid. Layer on/off is not global freeze or lock. Common `ifccad::entity`
has optional `visible` default true for all native entities, including
geometry, instances, Text/MText and viewports. Viewport-local `visible` is
removed; viewport enabled/locked status remains independent. Hidden content
retains its ordinary ownership, draw order and geometry/bounds meaning.

Layer appearance directly contains an explicit `color` choice, optional `opacity` in `[0,1]` defaulting to 1, `linePattern` as a same-drawing pattern-definition path, and nonnegative `lineWeight` in millimetres. Each native entity has these four properties independently as `{ "mode": "ByLayer" }`, `{ "mode": "ByBlock" }`, or `{ "mode": "Explicit", "value": ... }`; omitted properties or the omitted whole appearance object mean ByLayer. Modes survive readback; no appearance definition or binding node exists. For an explicit entity pattern, `value` is that same complete path; inherited modes must have no value. The typed API uses `IfccadLinePatternId(u64)`. Literal names such as `Continuous` are not references and are rejected.

Concrete color is `{ "rgb": [255, 0, 0] }`, optionally extended with
`indexedColor: {system,index}` and `namedColor: {catalog,name}`. RGB has exactly
three integers 0â€“255. Index is uint64; identity strings are nonempty. Indexed
and named identity may coexist; RGB retains the concrete fallback. Native
validation does not resolve catalogues or calculate ACI colors. ByLayer/ByBlock
remain separate appearance modes, not concrete index values. Unknown nested
fields, explicit null metadata and removed `#RRGGBB` color strings are rejected.
The Rust type is `IfccadColor`; the same color choice applies to MText inline
and background colors and editable native appearance on opaque content. The provisional color migration does not alter codec-specific preservation payloads.

Color is an exclusive Foreground or concrete choice. Foreground is encoded as
the closed object `{"kind":"Foreground"}` and carries no RGB/indexed/named
value. Concrete color has required RGB bytes and optional indexed/named identity;
its existing physical shape is retained. A concrete indexed color with system
ASCII-case-insensitively `ACI` and index 7 is invalid. Use Foreground, even when
its current display matches RGB white or black. Unknown/mixed choices and null
color values are invalid. Optional enclosing column slots keep their own
nullability rules. These constraints apply to all native color locations,
including text, viewport overrides and editable opaque common appearance.

After inheritance/viewport overrides, resolve Foreground against the effective
opaque sRGB background for that occurrence. Normalize components to c in [0,1]
and linearize with c/12.92 when c <= 0.04045, otherwise
((c+0.055)/1.055)^2.4. With L = 0.2126 R + 0.7152 G + 0.0722 B, select black
when (L+0.05)/0.05 >= 1.05/(L+0.05), and white otherwise. Thus black backgrounds
yield white and white backgrounds yield black. The selected RGB is not stored
in the document. This native rule does not claim AutoCAD palette reproduction.
Canvas-background-fill and ByLayer/ByBlock remain distinct meanings.


The stored modes retain ordinary CAD intent per occurrence: Explicit supplies its own value, ByLayer uses the effective layer, and ByBlock defers to the containing block instance's corresponding property. An entity on the layer *named* `0` inside a block definition inherits the containing instance's effective layer; nested layer-0 and ByBlock chains continue outward through instances. A top-level ByBlock mode remains stored but has no universal effective fallback in this proof. The document has no resolved-appearance field. The experimental reader validates references, layer names, modes and explicit values but does not compute effective appearance; rendering or conversion may do that per occurrence.

## Named line patterns

A definition's path supplies its identity; the payload has no repeated ID. Names
are unique under Unicode 17 full case folding, without trimming or Unicode
normalization. `ByLayer` and `ByBlock` are modes, never definition names.
`Continuous` is reserved for an empty array, but has no reserved numeric ID.
Any other named empty definition is also valid. The reader never synthesizes a
Continuous definition. Layer and explicit entity targets must exist with the
`ifccad::linePattern` role in this drawing and be included in drawing children.
A later fragment replaces the whole `ifccad::linePattern` value, including its
array, before these checks; it does not concatenate elements.

Positive values are strokes, negative values are gaps and zero is a dot. Empty
means continuous. A nonempty array needs at least two elements, a nonnegative
first element, finite values and a finite positive sum of absolute lengths. No
strict alternation is required. Lengths use the owning geometry's coordinate
unit (drawing unit for Model/blocks, sheet unit for direct Paper geometry).
Drawing and entity scales multiply the base lengths. The stored `perSegment`
polyline mode restarts per segment; `continuous` advances along the path. CAD
alignment A semantics apply, without adding a renderer or resolved appearance.
Block occurrence scaling and inherited properties are evaluated downstream.

The schema uses current IFCX `Object`, `Array`, `Real`, `String` and `Enum`
descriptions. Path target roles, Unicode uniqueness, finite sums, scale defaults
and mode-dependent requirements are profile rules enforced by the reader, not
new IFCX core syntax. Text/shape segments, PSLTSCALE, annotation scaling and new
entity creation settings remain outside the native profile.

## Prototype boundary

The strict reader and writer are in `src/ifccad/`, exported directly by `ifccad`.
Production IFCX JSON and standalone CBOR share the logical contract and strict
readback. Native Zstd framing is optional. CAD conversion belongs to the shared
`opencaddocument` route, independently of the core; its direction-specific
coverage documents define conversion limits. The direct converter and OCDraw
are archived outside active dependencies. Native storage does not establish a
CAD renderer, font layout, annotation-context engine or associative updates.

## Primitive geometry rules

All represented values are finite binary64. Readers and writers retain supplied
placement axes and radian parameters without normalization. A circular point is
`radius * (cos(t), sin(t))`; an elliptic point is
`(semiMajorRadius * cos(t), semiMinorRadius * sin(t))` in the placed local plane.
Arc sweeps satisfy `0 < abs(sweepParameter) < binary64 TAU`. Start parameters are
not reduced modulo a turn. Full circles/ellipses retain distinct kinds from arcs,
and equal-radius Ellipse remains Ellipse. Unknown primitive/placement members,
missing fields and explicit null values are invalid. Direct XYZ geometry has no
supporting placement attribute.

A typed planar polyline has one finite outgoing bulge per vertex. Wire omission
resolves to all zero; a present array must exactly match the vertex count. A
nonzero bulge represents signed included angle `4 * atan(bulge)`. Closed paths
activate every outgoing segment; the last bulge of an open path is retained but
not evaluated. Exactly coincident endpoints describe a point-shaped segment,
including when its finite outgoing bulge is nonzero. Both vertices, their order
and bulges MUST be retained; no deduplication, bulge reset/reassignment, inferred
radius/tangent or proximity epsilon is allowed. Only nonzero chords with nonzero
bulges supply contour curvature. CAD conversion MUST reject a nonzero source
bulged chord that newly collapses to coincident target endpoints. Straight repeats remain valid. Spatial polylines remain a separate straight XYZ
family even when coplanar. Neither native family has width or fit semantics.
These intrinsic rules use the same geometry predicates as OCDraw, through
independent model adapters; no OCDraw file or CAD runtime is needed.
## Optional bounds and explicit preparation

Model, Paper and block-definition values may include `bounds` with exactly
`min` and `max` finite ordered XYZ arrays. Empty owners require absence;
nonempty owners may omit bounds. Explicit null, partial or unknown fields fail.
Present bounds must contain the independently proven conservative geometry subset,
including complete curves, nested signed block transforms and Paper viewport
frames at Z=0. They are geometric metadata in the owner's coordinate unit,
independent of physical media. They do not define cropping or display visibility.
An actually empty-definition instance contributes its placement origin; a
nonempty definition with empty glyph extents does not acquire fabricated points.
`boundsQuality` may accompany a box as `enclosing` or `estimated`. Omission with
a present box declares enclosing. Quality without a box, explicit null quality
and stored partial boxes fail. A supplied enclosing glyph claim is a producer
declaration, not font-engine verification. Estimates are navigation aids; readers
must not use them to prove exclusion. Missing opaque/unavailable contributions
require absent bounds and derive `partial`, even when a known subset has extents.

`recompute_ifccad_document_bounds` is explicit and atomic. It validates authored
content while ignoring stale bounds, prepares all scopes, and only then replaces
all bounds and qualities. Failure changes no field. Native loading/encoding preserves valid
supplied bounds without recomputation. Transform evaluation for supplied-bounds
validation does not normalize or rewrite transforms. Owner identity domains
remain distinct: a layout and a block may have the same numeric ID.

`assess_ifccad_document_bounds` exposes independent enclosing/estimated/partial
quality, coverage and enclosure evidence. Availability may include estimated
glyph boxes; it does not certify contours. Glyph estimates and known primitive
subsets propagate through signed/nonuniform block transforms. Arithmetic checks
for known contributions remain hard with absent bounds and unavailable neighbours.

## Text and MText

The independent closed nested mapping is
[`supplemental-values-0.16.0.schema.json`](supplemental-values-0.16.0.schema.json). Its required
fields, enums, variant exclusivity, primitive types and unknown/null rejection
supplement the bundled IFCX module and semantic constraints described in
[`docs/text.md`](../../docs/text.md). No CAD formatting codes are interpreted by
native IO. Text runs and MText paragraph/inline boundaries, authored overrides,
literal Unicode, explicit false/zero and empty tab-stop resets remain unchanged.

Text styles are drawing children at `/cad/dN/textStyle/N`, with a nonempty,
NUL-free name unique under the pinned Unicode 17 full case fold, without trim or
normalization. The `ifccad::textStyle` value contains name, required symbolic font
request and style properties; ID is represented by the path, never repeated.
Unused styles survive native IO. Style IDs are independent zero-valid uint64
values. `nextTextStyleId` is positive and exceeds every live style ID; allocation
is checked and deletion does not lower it. Omission means 1 only for an empty
style domain without text references; present style records require the counter.
Counter-only empty domains retain advanced allocation history. No Standard style
or current-style workspace selection is synthesized by the core.

A native text entity has the existing `ifccad::entity` common attributes,
`ifccad::geom::placement`, and exactly one `ifccad::text` or `ifccad::mText`
drawable payload. Text cannot coexist with another drawable role. `style` is a
complete canonical same-drawing path to a text-style role, including IDs above
2^53. Text/MText are not eligible active Paper clip curves. Dormant references
retain the existing same-owner/exclusive constraints.

Text has anchored/wholeTextMiddle/aligned/fit layouts, literal decorated runs,
separate rotation/mirrors/shear and signed thickness. MText has ordered typed
paragraphs/inlines, separate characterFormat/paragraphFormat, all attachments,
flow, optional wrapping, static/dynamicAutoHeight/dynamicManualHeight columns and
background fill/padding/opacity/frame. Inline/background explicit colours use
this profile's concrete color values, independently of OCDraw identities. Distances
use owning coordinates; inline relative heights and indentation/tab factors use
nominal MText height. Font overrides replace the whole request. Layout overflow
does not truncate content, and source-independent validation shares only pure
text values and geometry helpers.

Finite paragraph indentation may leave zero or negative remaining wrap/column
space, including on the first line. Such overflow remains valid authored state.
Nominal height and explicit width remain positive; indent products and derived
width arithmetic must remain finite. This does not establish glyph/layout
fidelity or require clipping, normalization or content removal.

Composition replaces an entire repeated text/mText/textStyle attribute value.
LaterWins does not concatenate content arrays or merge nested overrides.
RejectConflicts rejects differing payloads. Final composition validates style
membership, role, references, identities, counters, layout and scope bounds.
Original fragments remain in the immutable source graph. Composed content outside
the CAD profile belongs to the document; see [other IFCX content](#other-ifcx-content).

## Opaque source preservation

A drawing may have a child `preservation` pointing to `/cad/dN/preservation`, with
an `ifccad::preservation` object containing envelope `version: 2` and a required
`sources` array. Source context IDs are unique nonempty strings; provider/revision
are nonempty, origin is cadDocument/dwg/dxf and optional sourceVersion is omitted
when unavailable. Collection children `rN` point to `/cad/dN/preservation/rN`.
Record IDs form an independent positive uint64 domain, derived solely from paths.
The optional drawing `nextPreservationRecordId` is required whenever a collection
exists; without a collection it is omitted only at the untouched default 1.
Present watermarks must be positive and exceed every record ID; reservations and
deletions persist. A native file without a preservation domain may omit its untouched default
watermark. Its imported or inline schema must still match the current module.

A record has sourceId/sourceKey, category (entity/object/table/drawing/layout/shared),
role (complete/supplement/shared), representation (codecTyped/codecOpaque), optional
subject, dependencyCoverage (qualified/conservative/unknown), required bindings
and conditions arrays, and exactly one of an inline payload
{schema,version,kind,bytes} or a `storageBacking` record path. A backed record
has a live opaque subject. Its backing is a subject-free Shared record in the
same drawing and source, with an inline payload. Bindings contain
slot/sourceKey/target; conditions contain target/predicate/version/baseline.
Targets contain only role/path. Roles drawing/entity/layer/linePattern/layout/
blockDefinition/record must match a canonical same-drawing complete path in that
identity domain. Layout/block IDs may coincide but their roles/paths cannot alias.
Payload/baseline bytes use canonical padded standard Base64. Positive payload and
predicate versions and nonempty schemas/predicates are required. Optional fields
are omitted; explicit null does not represent absence. Unknown core fields fail.
Unknown provider schemas and predicates remain byte-transportable.

An ordered drawable `/cad/dN/eN` is either native or has only
`ifccad::opaqueEntity` among CAD attributes. That opaque attribute has required
preservationRecord (full record path) and visible (Boolean), with optional
nativeLayer (full layer path) and nativeAppearance {appearance,linePatternScale}.
Present common values obey native constraints; absent values remain unavailable.
No native entity/kind/placement attribute may coexist. Its record must be a
complete entity record with the exact matching live entity subject. Detached
archives explicitly clear subject and have no draw-order position/export obligation.
Bindings and conditions are soft dependencies, so missing targets and record cycles
remain storage-valid; labeling coverage qualified does not grant restoration.

Composition merges node attribute keys. LaterWins replaces an entire repeated
opaqueEntity/preservationRecord value; RejectConflicts refuses differing values.
No recursive payload/baseline merge is allowed. Validate the final composed
projection and all hard opaque/subject/common links. The immutable original source
graph remains distinct from fresh logical encoding.

Opaque geometry makes complete bounds unavailable in its direct owner and every
reachable instance owner, including unused definitions. Those bounds must be absent;
Empty and Unavailable differ, so an opaque-only block cannot use an empty-origin
fallback. Native validation and transactional bounds preparation remain active.
Opaque clip references require dormant state, same Paper ownership and exclusive
use; active boundaries need supported native geometry.

The initial IFCCAD adapter qualifies only typed SPLINE snapshots. Capture, restoration
and physical CAD exchange are separately reported; no native spline evaluator or
exact original-storage replay is claimed. See `docs/preservation.md` for predicates,
coordinate meaning, source namespace rebinding and current pinned target restrictions.

## Drawing workspace

Optional workspace snapshots use `ifccad::drawingWorkspace` (current Layer and
active layout), `ifccad::modelViewState` (optional current Model UCS and active
window), drawing-owned `ifccad::ucsDefinition` and `ifccad::modelWindow` nodes,
`ifccad::paperCanvas` on a Paper layout, and `ifccad::viewportWorkspace` on an
authored Paper viewport. These records do not enter entity order or bounds.
The drawing's `modelWindows` reference array is the sole window order; graph
node and child-key order are incidental. References use complete same-drawing
paths. World, Named and Unnamed selections have distinct allowed fields.

UCS and model windows use independent persistent `nextUcsId` and
`nextModelWindowId` allocation watermarks. They exceed all live IDs and never
reduce after deletion. Actual workspace families require both explicit counters;
legacy CAD-only input without workspace identities may use initial values of 1.
Writers emit both counters. Native IDs never pass through floating point.

Model window and authored model-viewport workspace coordinates use drawing
units; Paper canvas values use that layout's Paper coordinates. No scale is
inferred from media. Stored UCS and its activation flag remain independent from
optional current state. Missing current choices stay unspecified. A current UCS
requires a known active Paper context; an active viewport has a workspace in the
same layout. A viewport workspace can exist without a canvas snapshot.

Canvas frames preserve finite XYZ center and positive dimensions without
contributing geometry. Grid spacing is finite and nonnegative; snap spacing is
positive while enabled and nonnegative while disabled. Preserve dormant values.
Intrinsic view, clip, grid and snap rules are shared with OCDraw through the
runtime-independent workspace kernel. Unknown fields/variants, foreign references,
nonfinite scalars, invalid activation consistency and counter exhaustion remain
errors. IFCX composition retains its established whole-attribute semantics.

## Solid Hatch

An ordinary entity may have ifccad::hatch plus the required shared placement.
The body stores loops, areaRule (normal/outer/ignore), joinTolerance and fill.
The active profile supports solid, linePattern and gradient fill. Nested boundary kinds are
closed polyline, full circle/ellipse and ordered line/circularArc/ellipticArc
edges, in local XY numeric arrays. Variant fields are closed and checked by
the profile; IFCX Object/Array descriptions alone do not express those unions.

joinTolerance defaults to the binary64 value of 1e-9 in local coordinates.
Every ordered edge join, including closing join, requires a proof within that
stored limit. Exact zero, proven exceedance and insufficient numerical proof
remain distinct. IO does not snap, normalize, triangulate or regenerate bounds.

A loop may store ordered `sources`, default empty, as canonical complete
same-drawing entity paths. Eligible whole-object targets are Line, Circle, Arc,
Ellipse/EllipseArc, open/closed PlanarPolyline and SpatialPolyline, Text, MText,
local BlockInstance and Paper Viewport in the same direct owner. Order and
duplicates survive without implying segment or edge correspondence. Missing,
wrong-kind and wrong-owner references fail even when the Hatch-wide
`associationEnabled` switch is false (default). True without groups is valid
unbound state. Explicit detach removes the entire affected group and retains
contour, fill and flags. No current geometric agreement is asserted or checked.

Optional loop `provenance` has only fromSourceObjects, derivedFromPickPoint,
outermostHint and textBox, default false; a present all-false record is invalid.
Independent `textIsland`, default false, preserves special text-loop fill
classification, including the Solid-fill exception for text loops surrounded
by an even number of outer loops. It is not a generic hole or provenance hint.
All fills retain this classification; no flag is inferred from current nesting,
source lists or font bounds. Pattern/gradient fill evaluation is unassessed.

The complete ifccad::hatch value is replaced by a later fragment, including
its loops array. Nested keys are ordinary typed values, not independent nodes
or attribute maps. Unknown fields, null optional references and
unavailable fill variants fail. Native-placement is the qualified baseline;
the separate xformop experiment does not automatically gain Hatch support.

All stored contour geometry contributes conservative enclosure evidence,
without nesting or intersection classification. Optional scopebounds remain
optional; supplied boxes require enclosure. Full intersection audit, pattern
fill, gradients, spline boundaries and runtime association updates are
separate capabilities.

### Native embedded pattern fill

`ifccad::hatch.fill` also admits LinePattern with explicit local families,
origin/rotation/scale and ordered dash/gap/dot values. Names are literal metadata,
not resource links. Native fill/period rules are IFCCAD-HATCH-004; whole attribute
replacement remains unchanged. Storage/readback support does not by itself
qualify CAD pattern preparation or fill rendering. Numeric CAD proof and source
context admission are documented separately as those routes are qualified.

## Ordinary Dimension

`ifccad::dimension` is an independent native drawable attribute with a closed
definition (linear, aligned, radius, diameter, angularTwoLines,
angularThreePoints, ordinate, arcLength or joggedRadius), style reference,
textPlacement, label, sparse overrides
and optional associations. `ifccad::geom::placement` supplies the common local XY
plane. Independent measurement anchors are local XYZ; linear/aligned use
required firstPoint/secondPoint. Presentation positions such as
dimensionLinePoint and explicit text position are local XY in that plane.
The third placement axis is the exact cross product of the stored X/Y axes,
without renormalizing them. Measurement uses the XY projections, retaining
reference Z without adding it to the distance. Unknown fields, short reference
arrays and XYZ dimension-line points are rejected; the experimental schema
does not infer a zero Z for older XY definitions. The whole attribute replaces on LaterWins composition; no nested graph
nodes or per-field merge behavior are implied. Unknown fields and null optionals
are invalid. Annotative contexts remain later work.
Explicit text rotation is an offset from the dimension's default text orientation,
including the effective orientation policy. An explicit extensionDirectionAngle
is an absolute direction in the stored local XY plane.

Drawing-owned `ifccad::dimensionStyle` nodes have canonical paths
`/cad/dN/dimensionStyle/K`, independent zero-valid uint64 IDs, names unique under
the existing case-folding convention, complete settings and sparse typeOverrides.
Unused records remain drawing children. `nextDimensionStyleId` is positive and
greater than every live style ID, retains deletion history and is required when
style records exist. IDs, paths and counters remain exact beyond 2^53.

Settings resolve base Ã¢â€ â€™ type-specific Ã¢â€ â€™ per-entity overrides. Presence of a leaf,
including false, zero, empty text and explicit reset, is retained independently of
its effective value. TextStyle, marker block and line-pattern refs are complete
same-drawing paths, never stream indices, numeric handles or implicit defaults.
Definitions and type-settings keys register all nine kinds. The closed field
inventory is specified by the module and supplemental schema, independently of
any CAD runtime's available representations.

The dimension stores its measurement points and presentation intent; it has no
authoritative stored measurement or CAD picture block. Measurement and label
formatting follow the shared pure value rules, without following source refs or
loading fonts. Positive presentation scale is independent of the positive
distance-measure factor; its allOwners/paperOnly application never infers units
or viewport rescaling. Linear zero projections and zero aligned distances remain
valid; unavailable required derived arithmetic is a hard error.

Associations select a kind-eligible measurement role on a resolving same-owner
source by position/start/end/center/vertex(index), circlePoint(angle),
arcPoint(fraction), or segmentPoint(index,fraction). Angles are finite in the
source circle's stored local basis. Fractions are finite in [0,1], following
stored directed arc/segment order. Segment indexes address active segments;
the dormant last segment of an open polyline is ineligible. Planar bulged and
straight spatial segments are eligible. Role duplicates, incompatible geometry,
out-of-range indices and wrong owners are invalid. Stored points need not currently
agree with the source. Source edits do not update a Dimension during IO; source
deletion requires explicit detach/rebind/delete. Local marker dependencies join
ordinary block references in cycle validation, including unused definitions.

Definition points alone do not certify display bounds. Unavailable layout gives
partial coverage under the existing bounds lifecycle; known primitive contributions
still receive independent checks. Annotative Text/MText and Dimension share a
separate future slice; runtime associativity belongs to an editor or update engine.

Radius and jogged radius measure projected center-to-curve distance; diameter
measures the distance between its ordered diameter endpoints. Distinct projected
points are required. Radial leader lengths are finite and nonnegative. Jog and
display-center points affect presentation only. Two-line angles require a unique
finite projected line intersection, nonzero legs, explicit ray signs and directed
traversal; three-point angles require two nonzero projected vertex legs. The
selected angular measure is nonempty and below one full turn. Dimension arc
points must differ from the projected vertex. Ordinate measures the projected
feature-minus-origin component along its finite axis angle, either signed or
absolute. Arc length measures positive radius times the absolute directed span:
partial spans are finite and strictly between zero and one full turn in absolute
value, while full spans explicitly retain traversal. Start parameters are not
normalized. Arc leader endpoints, when present, are ordered local XY.

The shared kind-aware formatter adds R, Ã˜, and the selected arc symbol only to
generated measurement tokens; literal text remains literal. Above arc placement
is retained in structured derived fragments. Plain text projects it as a leading
arc glyph. Angle formats do not apply the distance factor. Definitions, optional
relations, text/style intent and optional stored graphics remain independent.
### Complex line pattern migration

The active provisional profile uses shared drawing-owned external sources
for SHX symbol markers, font files, plot tables and table files as well as XREF
sources. Markers retain typed text/symbol semantics and complete drawing-local
references; file identity belongs to `nextExternalSourceId`. The former symbol
and plot-source registries and counters are retired. Plain numeric pattern
elements keep their wire spelling; use `LinePatternElement::simple(length)`
for plain Rust entries. Upright remains an exclusive finite-angle rotation mode.
See profile-rules-0.16.0.md and ../../docs/external-sources.md for source roles,
locators and consumer-specific bindings. External resolution and embedding are
not core IO responsibilities.

## Hatch gradient settings

`fill.kind = gradient` selects the separate optional `gradient` state. Active
Gradient requires type and exactly two concrete endpoint colors (positions 0/1).
Solid/LinePattern can retain partial inactive settings without type or colors.
Known types: linear, cylinder, inverseCylinder, spherical, inverseSpherical,
hemispherical, inverseHemispherical, curved, inverseCurved.
Rotation is finite local radians, never normalized; shift/tint are finite in
[0,1]. Defaults: rotation=0, shift=0, colorMode=twoColor, tint=0.
colorMode is oneColor/twoColor independently of the two stored colors; IO never
generates color 2 from tint. Colors use the existing concrete RGB and optional
indexed/named identity. Inherited colors, per-stop alpha and unknown fields
are unavailable. A present state without type/colors and with all defaults is
invalid; omit it. Native validity is separate from CAD and rendering qualification.

IFCCAD omits absent state; gradient:null is invalid. Whole Hatch-attribute
replacement includes gradient state, without nested merging.

Gradient endpoints require concrete fixed RGB colors; Foreground is not a
gradient endpoint. Concrete ACI 7 identity remains invalid under the common
color contract. No background-dependent endpoint is resolved during IO.

## SOLID and TRACE

`ifccad::geom::solid` and `ifccad::geom::trace` are distinct drawable payloads,
sharing `geometryFilledExtras`. Each requires sibling `ifccad::geom::placement`
and exactly four numeric local XY `corners`; `thickness` is optional with default
**+0.0**. Null/unknown members and additional geometry payloads are rejected.
Composition replaces each complete attribute with LaterWins, without merging
corner members. Writers omit +0 thickness, retain explicit -0 and preserve all
four slots. CAD boundary order is **1,2,4,3**; no sorting or deduplication occurs.

Every finite corner combination is allowed, including crossings, overlap,
retracing, repeated corners and line/point collapse. No minimum area, simplicity,
convexity, distinct-point count or surface cover is a validity condition.
`IFCCAD-FILLED-001` rejects nonfinite intrinsic values. `IFCCAD-FILLED-002`
rejects invalid placement or unavailable finite conservative enclosure.
For stored axes U,V, N=UÃ—V is evaluated exactly without normalization;
B_i=O+U*x_i+V*y_i, T_i=B_i+N*thickness. The parameter enclosure covers all four
base and all four top points, even when they coincide. It is not a universal
rendered footprint or a host filling rule. Appearance/layer fields remain
stored; line pattern/lineweight do not expand this parameter enclosure.

Neither kind becomes a Hatch source, active viewport clip or Dimension-selector
target. Native records contain no topology/proof/render flags. Conversion
requires its ordinary hard position evidence independently of optional simple
surface correspondence; absent surface evidence does not invalidate, omit or
lose a finite descriptor. Viewer rendering remains unassessed.

Dimension owns optional independent graphics, projected as canonical child groups/parts in IFCX. No identity allocation or freshness evaluation is introduced; see [profile rules](profile-rules-0.16.0.md#owned-dimension-graphics).

## Independent Hatch editing state

`ifccad::hatch.classicSettings` and `.boundaryConstruction` are optional closed
non-null records with the defaults, authored presence and intrinsic validation
in [IFCCAD-HATCH-006](profile-rules-0.16.0.md#hatch-editing-state). They do not
alter active fill, stored contours, source references, placement or allocation.
No automatic recipe synchronization, gap policy, source regeneration or precise
selector is introduced. The active CBOR mapping stores the same logical contract.

Classic `definitionLines` store direct effective local XY definitions rather than
normalized active families. Their closed fields and intrinsic validation follow
IFCCAD-HATCH-006. Draft JSON `families` and classic CBOR code 8 are rejected;
published mapping revision 1 uses classic code 9 with no historical draft reader.

Complex line-pattern markers support exclusive relative, absolute and upright
rotation with a finite stored radian angle. Upright follows the tangent while
allowing a half-turn for readability. IFCX uses `rotation.mode: "upright"`;
CBOR mapping revision 1 uses LinePatternRotation variant 2. This is stored
marker semantics, with the existing unassessed external glyph/display boundary.

## Primitive extrusion extension

Point, LineSegment, Circle, Arc and PlanarPolyline MUST accept optional finite
signed `thickness` with intrinsic +0 default, ordinary and saved graphics alike.
Writers MUST omit only exact +0, retain -0, and reject null/unknown members.
Placed primitives use the exact stored-axis cross product as sweep direction.
LineSegment MUST additionally accept `extrusionDirection` with default [0,0,1],
finite components and exact squared-length error at most the binary64 nearest
1e-12; native IO MUST NOT normalize it, even for zero thickness. Endpoints remain
scope-space XYZ. Width and lineweight semantics are independent. Paper clip and
source selectors retain base-contour meaning. Display bounds MUST include the
sweep without upgrading existing Partial quality. See
[extrusion thickness](../../docs/geometry/extrusion-thickness.md) for the shared
bounds and active development-conversion boundaries. Normative cases live in
conformance/next, including valid-extrusion and invalid direction/null records.

## Authored font and SHX source requests

The existing FontRequest fields remain authored selectors, not loaded fonts.
SHX sources additionally accept optional `cadFileName` for the original CAD
request, including path text; `fileName` remains its required exact lexical
basename. See profile-rules-0.16.0.md for the platform-independent derivation and
validation. No origin/base, URI resolution, content hash, embedding or persistent
resolution status is implied. Applications report missing/substitute outcomes
separately without overwriting the request or upgrading glyph bounds evidence.

## XREF placement inherited from published profile 13

XREF now uses the existing BlockInstance transform value (O/X/Y, radians, signed
nonzero finite XYZ scale) and allows Model, Paper and local-block ownership.
The scalar-scale/separate-geom-placement form from published profile0.12 is not
part of this contract. Source base points and effective unit scaling apply once;
source bytes are external. The placement-A contract was distributed through
OCS v2026.48 with native commit `207a5ad6` and is frozen as profile13/CBOR13.
The subsequent shared SHX/font, CTB/STB and table-file sources and instance
clips use this new unpublished profile14/CBOR14 contract. Preservation envelope2
and Zstd transport1 are unchanged.

## Draft14 instance clipping extension

The unpublished combined draft also adds owned clips to Xref and ordinary
BlockInstance. Clip-local coordinates map into unplaced source/definition space;
existing instance/base-point/unit placement stays outside that map. Rigid uses
the existing O/X/Y value; Affine retains ordered forward/inverse factors. Stored
boundaries, enabled state, signed depths and known inverted records are explicit.
This changes neither general entity placement nor the supported solid families.
The existing OCS planar renderer is not a new full3D volume-clipping implementation.
See [instance clips](../../docs/instance-clips.md); development/downstream
qualification is separate from publication of this combined draft.

# Complex line patterns

Native model/validation/storage sections remain active. Direct `ifccad-convert`
exchange and codec qualification below describe the [archived reference](converter-parking.md);
the [shared Document route](architecture/explorer-document-route.md) has its own coverage.

OCDraw and the independent IFCCAD profile support ordered line pattern elements
with optional text or symbol markers. The core model stores requests and local
references; it does not load fonts, resolve filesystem paths or render SHX glyphs.
See the active schemas and conformance cases for the normative serialized contract.

## Elements and progression

A plain number keeps the existing meaning: positive is a stroke, negative is a
gap, and zero is a dot. A marked element has `length` and `marker`. Its signed
length retains stroke/gap progression, but zero places the marker without an
additional dot. An empty definition remains a separately named continuous line.
A nonempty pattern starts with a nonnegative length and has a finite positive
sum of absolute lengths. A simple definition needs at least two elements; a
complex definition may have one. Marker presence does not make a zero period valid.

For example, an OCDraw pattern can contain:

```json
[
  10,
  {"length":0,"marker":{"kind":"text","text":"GAS","textStyleId":1}},
  -4,
  {"length":0,"marker":{"kind":"symbol","symbolSourceId":2,"shapeNumber":42}},
  -4
]
```

Text is a literal string and references an ordinary drawing-local text style.
Symbols reference a separate drawing-local source and a nonnegative `u32` shape
selector. The two identity domains are independent. Unused styles, sources and
definitions remain meaningful records. Duplicate source filenames do not merge IDs.

Every marker has a positive finite `scale`, a finite two-component `offset`
(along and perpendicular to the line), and `rotation` with `relative`, `absolute` or `upright` mode and a finite angle in radians. Defaults are scale 1, offset
`[0,0]` and relative angle 0; omission applies those defaults, while explicit
null is invalid. Writers omit exact default transform fields, preserving signed
zero and absolute-zero rotation; see [drawing defaults](drawing-defaults.md).
Relative rotation follows the tangent; absolute rotation requests a fixed drawing
orientation. Upright follows the tangent with a half-turn when needed to keep the
text or symbol readable. It is an exclusive marker rotation mode, independent of
ordinary Text/MText creation flags. A zero-angle upright mode remains explicit.
The stored mode is supported; evaluated glyph rendering remains unassessed.

## Symbol sources and identities

An IFCCAD symbol marker's `symbolSource` field references a shared
`ifccad::externalSource` node, for example `/cad/d1/externalSource/2`, with
content `{"format":"shx"}`. It shares the external-source identity domain
with fonts, plot tables, table files and drawing references. A source can serve
more than one consumer, while equal filenames do not merge distinct sources.
Text markers continue to reference an independent text-style resource.

The authoritative locator is `uriReference` or `searchFileName`, as described
in [external sources](external-sources.md). `cadPathSpelling` can retain the
original CAD request; it does not override the locator. Missing files are valid,
while missing, foreign or wrong-kind native references fail validation. The core
does not resolve or load SHX outlines. Embedding remains outside this contract.

The standalone generic `line_pattern::SymbolSource` helper still describes a CAD
request by basename and optional spelling. It is independent of the native
IFCCAD graph. Historical OCDraw tables are archived and are not an active model.

## Bounds and appearance

The host curve retains its geometric enclosure and numerical conversion proof.
Marker outlines contribute separate evidence. ByLayer, ByBlock and layer `0`
inside a definition are resolved per occurrence, including nested inserts; a
definition-only cache cannot substitute for those contexts. Point, Hatch,
Text/MText and viewport display geometry do not acquire line pattern markers.
Unused complex definitions do not change a resolved simple curve's bounds.

Text markers use the existing fontless text estimator. Nominal height is the
positive fixed style height multiplied by marker scale, or marker scale when
the style height is variable. The offset is not multiplied by marker scale.
Global and entity pattern scales apply to the entire marker contribution.
A conservative rotation-independent radius inflates the curve enclosure, then
uses the existing outward block transforms. This is an estimate, not a certified
glyph envelope. Empty text contributes no footprint.

SHX outlines are unavailable in the native core. Their presence makes the
derived scope assessment Partial. A valid stored producer box and its
Enclosing/Estimated claim remain intact, separately from this evidence. The
validator still rejects known curves or block occurrences outside that box;
estimated text outlines are not a hard containment requirement. Derived Partial
is never stored as a producer quality. Explicit bounds recomputation clears a
partial box and marks wholly estimated text bounds Estimated. Numerical failure
still fails atomically. Existing stricter opaque/unknown-geometry rules remain.

Inspection reports `linePatternReasons`, `enclosureVerified` and
`safeForNegativeQuery` alongside the stored claim. An unresolved symbol envelope
must not become a verified enclosure or support negative spatial queries.

## CAD conversion and qualification

Converters classify ordinary and shape STYLE roles before binding markers.
Text resolves to ordinary STYLE handles; SHX sources resolve to shape-file
STYLE handles. Separate source IDs produce separate anonymous shape records,
including equal filenames. Missing, contradictory or wrong-role internal
references are fatal. Source paths retain their basename with one located
locator-loss diagnostic per source; Reject refuses that loss.

Qualified marker values map through shared identity-free CAD scalar helpers.
The current proven selector range is 0..32767 on the CAD target. Negative CAD
selectors, larger native selectors and unsupported active style/source features
replace the complete definition with named continuous under Allow and receive a
located diagnostic. Reject refuses even unused unsupported definitions. No
dash-only partial approximation or unsigned reinterpretation is used. Nonfinite
values and invalid periods remain fatal, independently of loss policy.

AC1032 DXF/DWG tests check resolved STYLE relationships, marker content,
progression, scale, offsets and relative/absolute rotation through production
native readers. A manually authored DXF fixture independently specifies marker
flags and degree values. This qualification uses the unmodified dependency pin
documented in each converter's coverage contracts. Separate upright checks
qualify the native selector and the physical target boundary described below.

The Explorer entity catalogue contains continuous, dashed and GAS text patterns.
The retained IFCCAD `examples/ifccad/overview.ifcx` regression asset also contains
`ltypeshp.shx` shape 132, custom external shape 42, duplicate/unused sources,
mixed and empty definitions, and Model/Paper/block contexts. It is outside the
chooser and remains unchanged for historical evidence. The embedded editor may
resolve its own libraries; a successful preview does not certify every glyph.
See [example reproduction and extension](../examples/README.md) for the current
catalogue. Focused standalone authoring programs `write_line_patterns` and
`write_ifccad_line_patterns` remain available.

## Upright target-file qualification

Native IFCX and mutable CBOR mapping revision 1 retain upright rotation and its
finite radian angle for both text and SHX symbol markers. The current unmodified
codec pin is [audited here](geometry/opencadcodec-update-2026-10-23.md).
The reference codec writes upright as relative in DXF before AC1027. Its
standalone converter qualification compares the stored mode independently. The
former viewer disclosed a located loss under Allow and refused output under
Reject. The active Explorer uses the [shared route](architecture/explorer-document-route.md),
reports its upstream losses and offers no Reject policy or reference preflight.
The requested version is never substituted.
Focused physical checks cover the AC1024/AC1027 DXF boundary and DWG AC1024.
This qualifies stored mode/source linkage, not evaluated glyph display.

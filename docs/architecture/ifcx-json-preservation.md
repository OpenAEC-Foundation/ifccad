# Preserving additional IFCX data in a CAD editing session

23 December 2026 · [IFCCAD #48](https://github.com/OpenAEC-Foundation/ifccad/issues/48)
· Design review and first implementation in the opt-in IFCX JSON adapter.
The default writer and published identifiers remain unchanged.

**Start with one editable IFCX JSON file with persistent UUIDs.** A user
should be able to shorten a line, save it and find the same line, its source
objects and any unrelated data after reopening. An ordinary save must leave
other contributors' files alone.

## Step 2 · one IFCX JSON file

The [implementation](../../src/ifccad/experimental/content.rs) separates
additional links by parent role before restoring the CAD model.
[`IfccadDocument.ifcx`](../../src/ifccad/logical/model.rs) owns the editable
[`IfcxContent`](../../src/ifccad/logical/ifcx_content.rs). The UUID context
retains identity bindings, the schema import position and fragment history.
Cloning the document copies its additional content. Saving reads the current
document values, including edits and removals.
The [adapter guide](../experiments/uuid-drawing-context.md#additional-content-in-one-json-file)
describes the boundary and save errors. The [regressions](../../tests/support/experimental_content.rs)
exercise the two child cases below in drawings with UUIDs, fresh CAD handles,
empty targets, edits, block occurrences and unsupported saves. The observations
below apply to the pinned PR revisions. The native reader and writer of
profile 0.16 have since adopted the same split by owner, which resolves the
first of the three cases. The Document roundtrip and independent files remain
separate follow-ups.

The current Document pin needs the
[resource initializer patch](../../patches/opencaddocument-ifcx-content/README.md)
to build with this public Rust field. Replace the local override with a
compatible upstream pin before integration.

## What to reuse

| Reviewed source | Reuse | Boundary |
| --- | --- | --- |
| [IFCCAD #45, e2630d9](https://github.com/OpenAEC-Foundation/ifccad/pull/45) | [IfcxContent and IfcxNode](https://github.com/OpenAEC-Foundation/ifccad/blob/e2630d9eadb90868bf44c473d4c53a556a5bf080/src/ifccad/logical/ifcx_content.rs) carry extra header members, imports, declarations, keyed children, inheritance and attributes. Keep the validation that prevents a second copy of core CAD fields. | The [split and join](https://github.com/OpenAEC-Foundation/ifccad/blob/e2630d9eadb90868bf44c473d4c53a556a5bf080/src/ifccad/codec/json/content.rs#L40-L104) assume a composed graph with native CAD paths. The PR reads profiles 0.15 and 0.16 and writes 0.16. |
| [OpenCADDocument #49, 72d61f1](https://github.com/HakanSeven12/opencaddocument/pull/49) | Reuse the [object and drawing carriers](https://github.com/HakanSeven12/opencaddocument/blob/72d61f1ebf5cc82d5cd6a14b2d8b4b1e7ec6ebc0/src/ifccad_format/ifcx_content.rs) for editing. Exercise both short values and records larger than the application data limit. Preserve Document's own `dwg::` records. | The [export merge](https://github.com/HakanSeven12/opencaddocument/blob/72d61f1ebf5cc82d5cd6a14b2d8b4b1e7ec6ebc0/src/ifccad_format/records.rs#L707-L722) combines object data with independent nodes. Validate reference targets and ownership across that merge. |
| [IFCX JSON adapter, 40123e7f](https://github.com/OpenAEC-Foundation/ifccad/blob/40123e7fbdc8e4e24f48f099af0b474e9acf5fa3/src/ifccad/experimental/mod.rs) | Keep `UuidContext`, independent child keys, inherited occurrence paths, draw order and transactional readback. | At this revision the JSON reader required precisely the selected import, empty inline schemas and pinned properties. It mapped CAD paths and numbers for the native editor and could not consume the complete output of either PR directly. |

Adopt the generic content model once. The additional information should have
one authoritative representation per editable file. The UUID context supplies
bindings to current CAD objects. A source snapshot supplies evidence of what
was authored. Neither should replay an older copy over the editing result.
Keep the PR's mesh and image work, general compatibility commitment and
standalone CBOR revision out of this JSON integration decision.

## What the JSON probe found

The probe used [hello-cad from #45](https://github.com/OpenAEC-Foundation/ifccad/blob/e2630d9eadb90868bf44c473d4c53a556a5bf080/tests/fixtures/ifccad/hello-cad.ifcx)
and the two PR revisions above with acadrust `2006a73`. It attached synthetic
view, role and contributor attributes to the first two lines. Both generated
lines referred to one wall. One also referred to a column. After a layer
rename the native reader and writer preserved the extension values,
declarations and a header integer above 2⁵³. In a separate Document edit,
the preserving API retained the updated X endpoint (50 to 61.25), both roles,
all three contributor references and the original view revision through two
saves with a fresh import between them.

**Three cases block adoption without further work.** These are observations
from profile JSON. The house example with UUIDs was a negative control and #45
rejected it with `IFCCAD-WIRE-001`.

| Case | Observed outcome | Integration requirement |
| --- | --- | --- |
| Additional child on `/cad/d1/e1` | Numeric key `75` to an external node and named key `extra` to `/cad/d1/e2` both exist after composition but disappear from `IfcxContent` and written JSON. A named external link and explicit null survive. | Identify the owner before splitting. Preserve the edge or reject the unsupported case on read. |
| Ordinary Document import and export | The line moves from `/cad/d1/e1` to `/cad/d1/e91`. An incoming child and declared Reference still point to the absent old path. An identical literal correctly stays unchanged. No losses are reported. | Use the preserving API and verify destinations across handle changes. With that API the handle was 91 and the original entity path stayed valid in this case. |
| Independent empty node referenced by another node | The native JSON roundtrip keeps the target. The preserving Document export keeps the child link but drops its target before encoding, with no reported loss. | Retain explicitly authored empty nodes. Review the [empty-content filter](https://github.com/HakanSeven12/opencaddocument/blob/72d61f1ebf5cc82d5cd6a14b2d8b4b1e7ec6ebc0/src/ifccad_format/records.rs#L1896-L1916) separately from records already represented by CAD objects. |

The native writer also moved the profile import ahead of a preceding foreign
import and emitted one line node for two input fragments. The original source
and its editable projection therefore provide different guarantees.
The [strict writer](https://github.com/OpenAEC-Foundation/ifccad/blob/e2630d9eadb90868bf44c473d4c53a556a5bf080/src/ifccad/encode.rs#L38-L62)
compares against the document it receives. Data lost during an earlier read
or conversion cannot be recovered or detected by that comparison alone.

## Integration risks

### A path can change while its incoming links stay behind

Native paths include a drawing number and local object number. The IFCX JSON
adapter uses persistent UUIDs and occurrence paths through child keys. Resolve the
owner through the session binding on each import and export. References
between external IFCX objects can stay in their original path space. Translate
a reference to a CAD object only at a boundary that actually requires it.
Use the same binding for a node's own path, `children`, `inherits` and
schema-declared `Reference` values, including arrays and nested objects.
Do not globally replace strings that resemble identifiers.

For example, the [CAD reference mapper](../../src/ifccad/experimental/bridge.rs)
recognises field names such as `source` and `view`. Applied indiscriminately
to a projection attribute, it would try to resolve a project UUID as a CAD
node and could reject a perfectly usable offline drawing. Split before
remapping in both directions. Keep any host-specific path translation in
the Document adapter, with the original path and the live handle as inputs.

When an external schema is unavailable, keep unknown values opaque in their
authored path space. If an operation would require rewriting an ambiguous reference,
report the affected owner, property and target before saving. Keep the
original file and the previous bindings on failure. Preserve offline external
references. A deleted local object needs an explicit disposition for its
dependent data. A new object with a matching name must never inherit it by
accident.

### CAD ownership depends on context

The [native split](https://github.com/OpenAEC-Foundation/ifccad/blob/e2630d9eadb90868bf44c473d4c53a556a5bf080/src/ifccad/codec/json/content.rs#L72-L91)
classifies properties by the `ifccad::` prefix and child links by numeric key
or CAD target. That does not capture block inheritance, occurrence
overrides, or [USD transforms](../../src/ifccad/experimental/frames.rs).
Classify a node by its CAD role first. A CAD-owned placement consumes
`usd::xformop` once. The same property on a non-CAD node stays with that
node. Preserve `inherits.block` on a CAD occurrence and keep unrelated
inheritance separate. Only ownership slots can participate in draw order.

Keep the verified OpenAEC schema import in its original position among other imports.
Retain additional declarations, unknown header members and null opinions.
Do not relax [exact checks on the CAD definitions](../../src/ifccad/experimental/week.rs)
or permit unknown core fields to travel as opaque content. Reject a key
collision that would let two writers overwrite one another. Keep the names
and contents of unrelated imports unchanged and perform no network fetch.

### Composition loses authorship

[Source composition](../../src/ifccad/source/composition.rs) combines fragments
at a path before the document is projected. The [immutable source snapshot](../../src/ifccad/source/graph.rs)
can retain the original bytes. A map of composed values cannot say which
file or fragment contributed an opinion. Preserve the editable file boundary
before composition. With a CAD file and independently supplied layer, write
only the editable file's contributions. A composed export is an explicit
operation. If the caller provides only the composed result, do not claim to
reconstruct the original layers.

In particular, the [composition rules](../experiments/ifcx-upstream-gaps.md)
can remove an inheritance key when a later fragment supplies `null`.
Recording only the composed map loses that instruction. Keep the original
fragment for an untouched extension. In the first slice, report a conflict
if a modified property cannot be assigned to a writable layer unambiguously.

## First regression cases

| Action | Required observation on fresh readback |
| --- | --- |
| Move an endpoint and reorder the two generated lines | The geometry and order change. Each original UUID keeps its own contributors, role and child key. |
| Renumber a local handle | A child and a typed reference still resolve to the edited entity. An equal string literal stays byte-for-byte identical as a value. |
| Open an occurrence with a transform and an unrelated external property | Apply the transform once. Preserve the external property on its authored occurrence path. |
| Open with another import before the OpenAEC schema import, inline declarations and an independent node | Preserve import order, declarations and the node, including an empty node if one was authored. |
| Save with an unsupported compact target or ambiguous owner | Report the problem. Keep the earlier file and session bindings unchanged. |
| Load an undeclared CAD property or a changed pinned definition | Retain strict rejection. Additional content cannot bypass CAD validation. |

## Implementation order after review

1. **IFCX JSON adapter.** Start with a two-line extension fixture from
   [the projection plan](ifcx-projection-views.md). Split additional data
   before converting to the restricted CAD node shape in
   [parse and restore](../../src/ifccad/experimental/mod.rs). Keep strict
   validation for CAD. On write, restore stable paths and block structure,
   then join preserved content. Read back through the same public reader.
   Compare both the native document and the expected additional data,
   bindings and reference targets before committing the context.
   The original check in 40123e7f only verified the native projection after
   restore. It could miss a foreign value lost before that comparison.
2. **Document roundtrip.** Use explicit compatible pins for the two PRs and
   the IFCX JSON adapter. Check a fresh session with changed handles,
   a block definition with two occurrences and an attribute override.
   Reorder, edit and save twice. Exercise deletion, replacement, undo and
   redo, along with additional `dwg::` nodes. Compare actual targets even
   when conversion reports zero losses.
3. **Independent files.** Test an editable drawing alongside a separate
   projection layer and a missing project. Save the drawing without embedding
   imported content. Confirm the other files are unchanged, then reattach
   the same project by its object paths. Do not regenerate on open.
4. **Compact follow-up.** Only after JSON behaviour is established, apply
   the same reference and ownership tests to compact storage.

## Storage decision

The [experimental component format](../../src/ifccad/experimental/compact.rs)
is the preferred compact candidate. Its revision 7 index and tables already
use CBOR internally. The proposed phase-out concerns the standalone IFCCAD
mapping. The [draft field 33 in #45](https://github.com/OpenAEC-Foundation/ifccad/blob/e2630d9eadb90868bf44c473d4c53a556a5bf080/src/ifccad/codec/cbor/document_values.rs)
stores additional content as JSON text in that mapping. Nothing in the
IFCX JSON adapter depends on adding that field.

The current component snapshot reconstructs empty inline schemas, encodes
block inheritance specifically and assumes local indexed child targets.
Before widening JSON support, ensure unsupported compact writes fail
explicitly without discarding content or advancing bindings. A successor
needs separate identification and versioning, tests for all retained data
and a migration plan for downstream applications, including backups and
recovery. Reconcile [release policy](../releases.md), conformance, roadmap
and existing save behaviour before changing any published route. No automatic
conversion, removal of readers or new encoding default is part of this step.

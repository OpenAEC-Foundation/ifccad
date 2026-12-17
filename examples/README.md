# IFCCAD examples

Draft13 adds two independently clipped references to the catalogue's `Clipped
grid` block. The rectangle and concave polygon use the same occurrence-owned
clip contract as XREFs. The catalogue's existing Explorer entry is retained.
`cargo run -p ifccad --example write_ifccad_instance_clips -- NEW_OUTPUT_DIRECTORY`
generates the separate bounded review gallery and `Refs/Clip-source.ifccad`.
That gallery covers disabled/inverted clips, an affine frame, nested blocks,
Paper and two independently clipped references to one source. It is not a
qualification of full3D volume rendering.

The Explorer offers the entity catalogue and the floor plan:

| File | Purpose |
| --- | --- |
| `ifccad/entities.ifcx` | Native geometry, annotation and reuse in the existing numbered card grid, including a simple drawing XREF and an IFC-XREF plan. One of the existing two planar polylines carries a classic Polyline2D source-form/vertex-ID supplement; the closed bulged polyline remains a native control. |
| `ifccad/house.ifcx` | A fictitious 10000 x 12000 mm ground floor with wall hatching, actual openings, repeated door/window/furniture blocks, room labels, dimensions, north arrow and an A3 sheet at 1:100. |

The XREF card references `catalogue-source.dwg`, a small floor plan with a door
opening and an inner rectangle. Explorer supplies this bundled source explicitly
to source ID 2 when the built-in catalogue opens; ordinary user drawings do not
trigger filename search or automatic source downloads. The IFC-XREF card uses
`building.ifc`, two extruded 4 m walls 6 m apart, and the producer's accepted saved
plan at 1:125. Its continuity packet is copied verbatim from the selected fixture.
Offline display and source-backed reload remain separate host qualifications.
The current host's IFC source-picker limitation is recorded in the route coverage.
The example source files are packaged alongside the catalogue, not as extra
chooser entries.

The open planar polyline keeps its original three-vertex shape and thickness15.
Its real provider supplement restores classic POLYLINE with vertex IDs17,0,23;
the other existing closed/bulged sample stays native. The core-only catalogue
recipe remaps typed bindings and transports the production-written payload and
baseline verbatim. It does not interpret provider bytes or depend on a CAD runtime.
The seed and small DWG source are reproducible through
`cargo run -p viewer --example write_catalogue_cad_assets -- NEW_DIRECTORY`.
The source recipe records the fixed Document/codec pins through the workspace lock.
The selected two-wall IFC source/snapshot retains its original producer provenance;
no new IFC projection or performance measurement is claimed.

Both open with an authored Model view. Their Paper tabs contain locked orthographic
viewports and explicit millimetre plot mappings. One wide Dimensions section
groups all nine kinds in a three-by-three illustration. Each remains an ordinary
Model entity with an independent definition and an authored Generated picture,
including native SOLID arrowheads and measurement Text. Example captions and
reference lines/circles/arcs are independent ordinary entities, so rebuilding a
Dimension picture after a grip edit does not erase them. Linear projects the
same oblique reference span that the aligned example measures along its slope.
Each example stores native point-role links to its reference geometry. These
stored relationships do not certify automatic editor updates. Line/angle point
links have the active CAD mapping; circular parameter selectors and some arc
endpoint links are diagnosed if the DWG/DXF route cannot retain them. The
house dimensions retain independent
definitions without stored graphics and rely on CAD-host regeneration. Owned
parts do not add ordinary scope entities or duplicate stand-ins. The house uses whole millimetres; the catalogue uses up to two decimals
with trailing zeros suppressed. Units are stated on the drawing, not repeated in
every dimension label. Stored parts do not certify every CAD host's rendering.
SOLID shows a filled face and a filled arrowhead, as used in CAD symbols and
dimension pictures. Legacy TRACE shows a straight wide strip and two adjoining
strips with a mitred corner; their width is already expressed by the stored
corners. These SOLID/TRACE catalogue cases have zero extrusion thickness. Signed thickness,
concave, crossing and collapsed cases stay in regression and conformance tests
rather than the main entity catalogue. Their
parameter and CAD-type retention does not certify host filling; Solid Hatch
remains its own entity family.
The existing Text, MText, three Hatch, Block reference and nine Dimension samples
also carry saved contexts for scales 1:1 and 1:2. The default is 1:1; labels,
reference geometry and the house remain ordinary examples. Text, MText, Hatch and Block contexts carry authored presentations. The nine
StyleDriven Dimensions deliberately have membership-only contexts: their existing
base graphics are preserved without fabricating saved automatic text positions.
Complete Dimension snapshots and independent contextual pictures are covered by
the annotation conformance fixtures and physical CAD regression gallery. Stored
presentations remain independently inspectable from the base. No extra catalogue panel is needed.

The Point sample includes a separate cross so its position stays visible.

## Reproduction

Run `cargo run --example write_explorer_examples -- <new-directory>` from the
repository root. It builds both drawings, recomputes bounds, encodes them through
the production writer, strictly reads them back and normalizes example IDs/node
order. The program refuses to overwrite existing output files. Compare the new
files before replacing the two maintained assets. The focused check is
`cargo test -p ifccad --test explorer_examples`; WASM smoke also exercises both
curated examples through DXF/DWG production readback.

## Extending the catalogue

Edit `support/explorer_catalogue.rs`: add one `Sample` to `SAMPLES`, with a title,
a short note and a drawing function. Each function gets the lower-left local
origin of an 82 x 42 mm drawing area. The shared builder places the frame,
number and labels; adding entries automatically grows the four-column grid,
Paper viewport and initial Model view. Use the common authoring helpers in
`support/explorer_drawing.rs`; keep family-specific content in the sample.
Append entries to preserve the reading order. New resources need ordinary
drawing-local references and allocation counters, just like existing samples.
The grouped Dimension section is authored separately from those small cards.
It reuses the reviewed native gallery fixture, explicitly scales the illustrated
geometry and authors new labels through the shared formatter. It is an example
recipe, not a general regeneration engine. Model and Paper views grow with it.

Regenerate both maintained assets. The tests check recipe reproducibility,
strict validity, every current native family and catalogue growth across an
extra row. The exhaustive entity-kind match intentionally requires a coverage
decision when a native variant is introduced. Add new semantic variants to the
coverage assertions when a family expands; no test can infer every future
variant automatically. Do not present an unimplemented family as supported.

## Retained regression assets

`xrefs.ifcx` and its `xref-source.*`/`xref-detail.ifccad` assets remain focused
regressions for three drawing-source formats, mixed Model/Paper/local-block owners,
scales and clipping. They are excluded from the chooser and deployed bundle.
The expanded preservation A/B fixtures likewise remain verification material;
they do not create a second public catalogue or standalone example.


`overview.ifcx`, `text.ifcx`, `hatches.ifcx` and `dimensions.ifcx` remain unchanged
for focused tests and historical benchmark provenance. They are not in the
chooser or published site bundle. The catalogue reuses the qualified ordinary
Dimension style from `dimensions.ifcx`. The older overview still demonstrates
IFCX fragments, workspace and external SHX requests. No benchmark was rerun.
OCDraw assets remain parked in `legacy/ocdraw/examples`.

The separate local review gallery is generated by `cargo run --example extrusion_gallery -- --output <new-directory> --explorer`; retain its strictly read-back IFCX with the local review files. Its CAD/native control files were accepted on 30 October 2026. OCS #2361 tracks missing circle/arc extrusion display; stored properties and file conversion remain separate from rendering.

The Explorer variant adds an authored isometric Model view so the gallery is visible on opening. Its ordinary/saved geometry is exactly equal to the accepted control recipe; the control files are not regenerated or replaced by this camera-only variant.

The catalogue Point, Line segment, Circle, both Arc sweeps and both Planar polyline samples (one with a classic source supplement) have thickness 15 mm and keep their base at Z=0. The existing reference cross, grid, layout and reuse examples are retained; no new block or sample section is added. The separate extrusion gallery is not shipped in the example picker.

## Font and SHX request review gallery

`cargo run -p ifccad --example font_symbol_gallery -- NEW_OUTPUT_DIRECTORY`
produces a compact IFCX/CBOR review drawing with font variants, MText overrides,
saved annotation contexts and independent SHX source requests. Some requests
are deliberately fictitious: missing-resource warnings are expected. The paired
Document `font_symbol_review` example exports the same drawing to AC1032 DWG
and ASCII/binary DXF and checks resource requests and source bindings through
production readback. The gallery is a regression/review aid, separate from the
Explorer catalogue; it does not certify fonts, rendered glyphs or PDF output.

The catalogue reuses its existing `Catalogue marker` block. Its three ordinary,
rotated and mirrored references each own a CODE Text attribute (M-01, M-02, M-03)
and a NOTE MText attribute (Marker plus Alpha, Beta or Gamma). The strong native
ATTDEF references are explicit. Attribute labels are deliberately legible in the
INSERT owner's scope, independent of the marker geometry's rotation/mirroring.
The separate attribute gallery remains the bounded flag/field/context and ATTSYNC
review input; adding basic attributes does not create a second catalogue section.

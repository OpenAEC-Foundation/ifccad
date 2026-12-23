# IFCX projection views and editable CAD geometry

Decision of 23 December 2026 for [IFCCAD #47](https://github.com/OpenAEC-Foundation/ifccad/issues/47)
and [Open BIM Drawing #33](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/33).
This plan supersedes the proposed ownership in the original IFCCAD issue.
The attribute names below are proposals pending a shared schema release.

The first implementation targets IFCX JSON. See
[IFCCAD #48](https://github.com/OpenAEC-Foundation/ifccad/issues/48) and the
[JSON preservation review](ifcx-json-preservation.md) for the shared storage
work. The projection example exercises generic preservation independently
of the eventual names and release in Open BIM Drawing #33.

## Ownership

Open BIM Drawing defines the view and the links from generated geometry to
its BIM sources. It maintains the declarations, example, validation rules
and migration notes in the shared [IFCX schema](https://github.com/OpenAEC-Foundation/ifcx-schema)
under `parts/open-bim-drawing.ifcx`. Record the first compatible release in
Open BIM Drawing #33 and pin its exact definitions before integration.

IFCCAD owns the CAD geometry, drawing units, layouts, draw order and placement.
The initial design needs no new `ifccad::` attributes, placement type or changes
to the released profile and CBOR mapping. Adding shared declarations and
preserving them through a CAD editing session are separate deliverables.

## References

A view has a persistent UUID path. Its proposed `openaec::projection::view`
holds a reference to the source project, an optional storey reference, the
view type and direction, cut offset and positive depth in metres, and the
output selection. Generator, version and source revision describe the
evaluated input and process. Changing the file location does not change
project identity. The target layout and insertion transform belong to CAD.

On each generated CAD entity, `openaec::projection::source` points to the
view and every distinct contributing model object. The role is `Cut` or
`Projected`. The output selection admits one or both roles. Use IFCX
`Reference` values containing the original paths. A CAD handle, segment
index or STEP number cannot identify a persistent model object.

The example below shows two opinions on existing line paths. The view and
the model objects are defined elsewhere. The same attributes can be authored
inline on the CAD entities or supplied by a separate IFCX layer.

```json
[
  {
    "path": "e623b7fd-7b67-8a8b-8389-ccff00000005",
    "attributes": {
      "openaec::projection::source": {
        "view": "e623b7fd-7b67-8a8b-8389-ccff00000007",
        "role": "Cut",
        "elements": [
          "e623b7fd-7b67-8a8b-8389-ccff00000022",
          "e623b7fd-7b67-8a8b-8389-ccff00000023"
        ]
      }
    }
  },
  {
    "path": "e623b7fd-7b67-8a8b-8389-ccff00000006",
    "attributes": {
      "openaec::projection::source": {
        "view": "e623b7fd-7b67-8a8b-8389-ccff00000007",
        "role": "Projected",
        "elements": ["e623b7fd-7b67-8a8b-8389-ccff00000022"]
      }
    }
  }
]
```

The wall ending in `22` contributes to both lines. The column ending in
`23` contributes only to the cut. Derive inverse selection from incoming
references. Do not persist a second list of lines on the view.

## Two CAD workflows

| Workflow | Geometry and ownership | Editing and selection |
| --- | --- | --- |
| Editable view | Ordinary entities directly in a layout, each carrying the source relationship | Edit lines individually. Find the generated set by view reference. Leave manually drawn entities independent. |
| Reusable block | Generated entities inside an existing block definition, with the view link on the definition and source relationships on the members | Existing block instances supply position, rotation and scale. Editing the definition affects all instances. Identify a picked occurrence by its instance path and member. |

Open BIM Drawing #33 must specify the definition-level view link, including
an empty block. Do not invent a dummy contributor or duplicate the projection
recipe for every instance. For independent editable copies, a view reference
alone cannot distinguish placements. Define copy, explode, deletion and
local edit reconciliation with [Open BIM Drawing #14](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/14)
before promising automatic updates. Keep [geometric correspondence](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/7)
and [dimension reassociation](https://github.com/OpenAEC-Foundation/open-bim-drawing/issues/21)
separate from provenance.

## IFCCAD and OpenCADDocument handoff

1. Keep the [existing external IFC XREF route](../external-sources.md)
   unchanged. `ifccad::ifcView.source` continues to reference a drawing-local
   external IFC source, including the existing optional `storeyGlobalId` on
   the view. Preserve `ifccad::ifcXrefDefinition`, its comparison packet and
   the XREF placement. Do not reinterpret a source based on layer presence.
2. Use the shared definitions in place of the local experiment's
   `ifccad::projection` and `ifccad::projectedGeometry`. Keep the persistent
   view path, move the IFCX project reference and SI settings to the shared
   view, and leave the layout association with the existing CAD owner.
   Do not migrate ordinary external IFC recipes as part of this step.
3. Qualify generic preservation of foreign IFCX data in the
   [IFCX JSON adapter](../experiments/uuid-drawing-context.md)
   and the [Document conversion route](explorer-document-route.md).
   The [adapter](../../src/ifccad/experimental/content.rs) uses the
   generic content model from [IFCCAD PR #45](https://github.com/OpenAEC-Foundation/ifccad/pull/45)
   for a single JSON file. Preserve inline attributes on the same UUID during
   edits and keep separately authored layers separate unless the caller
   explicitly requests a composed export. Diagnose unsupported saves before
   any data loss.
4. Keep component snapshots outside the first delivery. Refuse an unsupported
   compact save before replacing the file. The proposed transition away from
   the standalone IFCCAD CBOR mapping is independent of XREF migration.
5. Consider retiring `ifccad::ifcView` only after OpenCADDocument supports
   the new route, existing XREF behaviour is covered and an explicit migration
   decision is made. Any later change to a published file contract follows
   the [release policy](../releases.md).

## Integration checks

- Exercise both example lines inline and through a separate layer. Check
  forward and inverse selection, two block placements and a direct line edit.
  Save, reopen and check object UUIDs, child keys, draw order, CAD millimetres,
  1.20 m cut offset, 1.30 m depth, source revision and every contributor.
- Open offline with the model missing. Keep geometry and unresolved paths.
  Reattach the same model from another file using its original paths.
  Opening must never regenerate geometry.
- Check empty or duplicate contributors, resolved targets of the wrong type
  and incompatible role/output combinations. Distinguish invalid references
  from unavailable model data. Recheck external IFC XREFs with and without
  a storey GlobalId.

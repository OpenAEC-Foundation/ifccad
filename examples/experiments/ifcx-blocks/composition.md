# Composing variant F with stable UUID paths

The experiment asks whether an override can keep addressing the same inherited
attribute through reordering, additions and edits in a stronger IFCX layer.
It uses the [buildingSMART composer](https://github.com/buildingSMART/IFC5-development/tree/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core)
and an additional CAD check. It proposes local conventions for
[discussion 156](https://github.com/buildingSMART/IFC5-development/discussions/156)
and [discussion 160](https://github.com/buildingSMART/IFC5-development/discussions/160).

## What the writer stores

[identity.py](identity.py) assigns a UUIDv8 once per direct node and once per
bound CAD attribute value. The latter already has a slot on an inherited
definition, so it only needs an attribute ID on its override. Each writer
draws a fresh 96-bit prefix, fixes the version and variant bits, then issues
32-bit big-endian suffixes from 1 through 4,294,967,295. It changes prefix on
exhaustion and avoids prefixes visible in the base. Independent writers have
90 random prefix bits. They cannot rule out a collision by construction.
Reopening a graph preserves all IDs. Importing the same CAD source from
scratch issues new ones.

Dynamic child keys are the child's UUID. Fixed roles such as `model` and
`MText` remain named. A slash means traversal through child keys. The parent
layout or block definition carries a complete `ifccad::experiment::drawOrder`
array of keys. Each occurrence inherits the definition's members and their
order. The order of CAD attribute records is independent.

Here is a reduced excerpt with illustrative UUIDs. The definition has two
members. The instance supplies the height of its CODE value. The geometry,
text, matrix and other properties are omitted for clarity.

```json
[
  {
    "path": "72586f67-240b-8aed-b273-000000000001",
    "children": {
      "72586f67-240b-8aed-b273-000000000002": "72586f67-240b-8aed-b273-000000000002",
      "72586f67-240b-8aed-b273-000000000003": "72586f67-240b-8aed-b273-000000000003"
    },
    "attributes": {
      "ifccad::experiment::drawOrder": [
        "72586f67-240b-8aed-b273-000000000002",
        "72586f67-240b-8aed-b273-000000000003"
      ]
    }
  },
  {
    "path": "72586f67-240b-8aed-b273-000000000004",
    "inherits": { "block": "72586f67-240b-8aed-b273-000000000001" }
  },
  {
    "path": "72586f67-240b-8aed-b273-000000000004/72586f67-240b-8aed-b273-000000000003",
    "attributes": { "ifccad::experiment::height": 9 }
  }
]
```

Reversing the array leaves the override path unchanged. The retained
pre-composition map connects the instance to its block. In the composed tree
both carry block metadata, so looking at that metadata alone loses the
distinction. The authored instance has no copied members, Body or insert marker.

## Reproduce

Use Python 3.11 or later, Node 24, a viewer CLI with strict IFCCAD 0.15
readback, and a local IFC5-development checkout containing commit
`1a63082ada967c683cfacee2005f8f749c8e1b79`. Run from the repository root with a
fresh output directory. Follow the shared runner policy on coordinated hosts.

```sh
python -B examples/experiments/ifcx-blocks/check_uuid.py NEW_FOLDER --viewer VIEWER --ifc5 IFC5_CHECKOUT
```

[check_uuid.py](check_uuid.py) writes `before.ifcx`, `edited.ifcx` and
`synced.ifcx` for six inserts, plus nested blocks and the attribute gallery
with model and paper layouts. Inspect `edited.ifcx` alongside the additional
data arrays in `reorder.json` and `override.json`. In `two-writers.json`
the first two arrays are independent changes and the third explicitly
reconciles their orders. Files ending in `-native.ifcx` are restored 0.15
snapshots for strict viewer readback. The `nested-override.json` change
targets a line in just one of two occurrences of the same nested block.
In `detached.ifcx` a literal value resembles an entity alias and the tag
matches a definition. The source has no binding, so the value stays separate.

[compose_uuid.ts](compose_uuid.ts) runs after the upstream modules pass the
digest check in [check.py](check.py). It concatenates authored data from weak
to strong, validates the inline experiment attributes, and uses the upstream
composition algorithm. The example import URI marks an experimental graph.
The check does not resolve imported schemas. The native viewer only receives
the CAD projection. Restoring that projection requires the original in-memory
alias map and watermarks. This is a bounded fixture adapter, with no change to
the Rust API, OCS persistence or binary storage. New membership changes are
tested at the composition boundary only.

## Observed results

On 21 December 2026 the pinned composer processed all 22 cases. The CAD
checks accepted 15 and rejected seven deliberately inconsistent inputs for
the expected reasons. The viewer strictly reopened seven materialized IFCCAD
0.15 snapshots. These checks cover no physical DWG or DXF roundtrip.

1. Reordering the layout and definition changes the native entity order.
   All six CODE and NOTE bindings, their individual property overrides and
   their composed text frames remain associated with the same occurrences.
2. A stronger layer can replace `drawOrder` locally. Removing an inherited
   member on just that occurrence requires a matching local list. An extra
   detached ATTRIB has its own attribute order and falls outside this list.
3. Two writers can both start at suffix 1 and insert different children
   into one block. The composer keeps both edges. Each writer supplied an
   entire order array, so the stronger array omits the other writer's child.
   The CAD check requires each drawable child key exactly once. It rejects
   the incomplete list. A final layer can supply an explicitly reconciled
   list without renaming either child.
4. Two edits that *only* reorder existing children both produce valid lists.
   The stronger layer wins. A membership check cannot detect lost intent in
   this case. Interactive merging would need a base revision and a policy
   for conflicting reorders.

The CAD check also rejects a miskeyed child, a duplicate order entry and
an unreachable override. These are local validation choices for the
experiment. The upstream composer need not diagnose them.

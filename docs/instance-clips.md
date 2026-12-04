# Instance clips

Draft profile0.14.0 / CBOR14 adds one owned clip value to ordinary block
instances and external drawing occurrences. The clip has no independent entity
ID, layer, source or draw order. A block definition is shared; each occurrence
can have its own clip. Model, Paper and block-definition owners follow the same
rule. This page describes the draft contract; downstream editing and release
qualification remain part of the XCLIP implementation slice.

`IfccadInstanceClip` contains boundary, placement, enabled, and optional signed
front/back depths. An absent clip has no effect. Disabling a clip retains its
entire definition and disables its effect, including depth clipping.

## Coordinates and placement

Clip-local `(u,v,w)` maps into the unplaced definition/source space. The ordinary
instance transform, including source base point and effective units, is applied
outside that map exactly once. Nested occurrences retain their existing placement
chain. The clip never requires loading an external source just to save its data.

The Rigid variant uses the existing `IfccadPlacement` O/X/Y contract, with Z=X×Y.
The Affine variant stores one to four finite nonsingular forward/inverse factors.
Each forward factor means O+Uu+Vv+Ww; an inverse factor means the inverse of that
stored map. Factors apply in list order. Native arithmetic uses exact stored
binary64 values and rounds the evaluated point once, without rewriting the
stored factors. Invalid inverses and unrepresentable evaluated results are
diagnosed. No epsilon-based Affine-to-Rigid conversion or identity fallback.

The optional back depth is a signed lower w-bound; front is a signed upper
w-bound. An omitted bound is unbounded. Both are inclusive, and back must not
exceed front; equality is permitted. CAD back-distance fields may use a different
sign convention and must be mapped rather than copied blindly.

## Boundaries

Rectangle retains two opposite UV corners, including their original order.
Both dimensions must be nonzero. Polygon retains an implicitly closed ordered
list of straight edges, with at least three finite useful vertices and no
self-intersection. An explicit repeated closing point may remain stored.

Regular clips use the outline as the operative region. Inverted clips separately
retain the user outline, the operative filter ring and the known CAD user and
comparison XYZ records. The filter ring may be finite and contain the supported
CAD pattern's connecting edges. Do not complement it again or replace it with an
invented infinite outside region. The comparison record's XY sequence must match
the filter ring, and the user record's XY sequence must match the outline. Their
XYZ data is retained; no implicit flattening or repair. Unknown CAD inversion
patterns need an explicit conversion diagnosis.

## File representation

IFCX JSON stores an optional `ifccad::instanceClip` attribute on Xref and ordinary
BlockInstance entities. It is not a second geometry placement or source record.
Closed discriminators select regular/inverted, rectangle/polygon and rigid/affine.
Rigid contains a `placement`; Affine contains `factors`. The clip requires boundary
and placement, defaults enabled to true, and omits absent frontClip/backClip.
Explicit null and unknown properties are rejected by the active typed values.

Drawing `instanceClipFrame` defaults to `displayOnly`. Other values are `hidden`
and `displayAndPlot`. This is a document display/plot policy, not per-source data.

CBOR14 retains entity codes8 and22. Body key4 is the optional clip for both
ordinary BlockInstance and Xref; Xref key2 remains reserved. Document key30 is
the frame policy, default2. The machine-readable active mapping defines all
record keys and tagged variant bodies. Released conformance collections remain
unchanged; new cases belong to `conformance/next`.

## Conversion and editing

The core remains independent of CAD runtimes. Document owns SpatialFilter,
dictionary and known XRecord mapping. An unsupported clip must never silently
become an unclipped occurrence. Native save with session context retains the
original clip parameterization when the current filter is unchanged. Current
edited, disabled or deleted filter data wins over retained native data.

When Studio imports a referenced drawing, its clipped block occurrences carry
their owned filter and inversion-record graphs onto fresh handles. Each outer
XREF keeps its independent clip. Reload replaces the imported graphs; a native
root save excludes the loaded source bodies and their owned clip objects.

Directly copyable CAD K/I0 factors keep their coefficients. Other native factor
chains can be projected to a CAD matrix only after exact rational combination
proves that every coefficient is binary64-representable. This target projection
does not rewrite the retained native factorization. A chain needing rounded matrix
baking is explicitly refused. Conversion that reconstructs a rigid Z coefficient
or redundant plane tuple with rounding reports a localized numerical loss; it
does not assert a global world-coordinate error bound. Contradictory CAD plane
metadata and malformed owned filter links are diagnosed and the unsupported
occurrence is omitted, rather than exported without clipping.

Native bounds stay conservative. A clip does not make an unavailable external
source complete. Storage of spatial clip definitions does not assert that the
existing OCS planar renderer implements full3D volume clipping. A new full3D
renderer, MINSERT, Bind extensions and other clip families are outside this slice.

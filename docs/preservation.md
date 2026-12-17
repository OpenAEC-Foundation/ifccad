# Preservation direction

Native model/validation/storage sections remain active. Direct `ifccad-convert`
exchange and codec qualification below describe the [archived reference](converter-parking.md);
the [shared Document route](architecture/explorer-document-route.md) has its own coverage.

IFCCAD is the active track. OCDraw descriptions below retain historical context;
its implementation and fixtures are parked. See [parking](ocdraw-parking.md).
Only IFCCAD code, schemas and current converter coverage define active behavior.

Historical reference-route qualification (2026-10-16): codec `325fa98d2b881f48e106a830d5cf161624f63131`
plus the explicit Dimension text-position repair; viewport repairs are upstream.
The [current audit](geometry/opencadcodec-update-2026-10-16.md) supersedes dated
pin/transport limitations below, including paper grid and DXF ShadePlot gates.

The profile 0.14 Explorer route qualifies MLINE and the bounded RAY/XLINE
preservation families. Its owner scopes include ModelSpace, PaperSpace and
existing local block definitions, including nested definitions. Document PRs [#19](https://github.com/HakanSeven12/opencaddocument/pull/19)
and [#27](https://github.com/HakanSeven12/opencaddocument/pull/27), and
Studio [#2957](https://github.com/HakanSeven12/OpenCADStudio/pull/2957), are merged.
The typed-spline pilots below describe the archived routes. Further entity
families, complex linetypes and raw/private source storage need their own scope
and qualification. See the [active coverage](architecture/explorer-document-route.md#shared-mline-preservation)
for integration and host evidence.

## Direction for expanding typed selection

The generic typed-selection foundation is merged in Document
[#34](https://github.com/HakanSeven12/opencaddocument/pull/34). The bounded
RAY/XLINE adapter follow-up is merged as
[#36](https://github.com/HakanSeven12/opencaddocument/pull/36). It uses the
existing IFCCAD preservation contract; it does not add native RAY/XLINE entities.
See the joint Explorer qualification below for its profile 0.14 integration.

The agreed expansion direction is to reuse the existing typed entity data and
centralize dependency handling. Capture, durable storage and reconstruction
should share one description of reference roles and supported dependencies.
Adding an ordinary entity family should principally add a coverage declaration
and focused verification, rather than duplicate its geometry model, binary
payload and reference-remapping implementation.

Start with a bounded group using the common owner/layer/linetype dependencies.
Keep the existing ModelSpace, PaperSpace and local block-owner behavior and the
qualified LINE/MLINE route. Broader support must retain explicit field coverage:
ordinary model serialization alone does not establish complete capture or safe
reconstruction. Newly encountered fields, attachments and dependencies require
an explicit decision; unsupported content must not be silently dropped.

Special cases may remain outside this contribution. Arbitrary block-definition
copying, associative graphs, XDATA/dictionaries, dynamic blocks, raw records and
private/shared codec storage need separate coverage. Source-byte exclusions
already reported by typed capture remain explicit. Expanding DocumentSelection
does not automatically enable new IFCCAD preservation families or qualify a new
Explorer build. Each family needs evidence from the exact integration that ships it.

### Classic POLYLINE selection and supplements

The current native-import repair is proposed in Document
[#41](https://github.com/HakanSeven12/opencaddocument/pull/41). It reserves required
classic child handles with the checked allocator while the CAD document is still
constructor-owned, before native entity/resource construction. Later construction
uses the same monotonic allocator, so these child IDs cannot be reissued. The
private reservation is consumed once by guarded restoration; this does not waive
the handle census for reconstruction in arbitrary existing CAD documents.
Final integration evidence belongs to the exact candidate in the coverage document.


The ordinary classic 2D POLYLINE selection and adapter contributions are merged,
including Document [#40](https://github.com/HakanSeven12/opencaddocument/pull/40)
and the Studio consumer [#4910](https://github.com/HakanSeven12/OpenCADStudio/pull/4910).
Selection handles VERTEX/SEQEND identities explicitly. The adapter retains source
form and vertex IDs beside the existing editable native PlanarPolyline. Fitted
and mesh polylines, raw records and unavailable original width-default presence
remain outside this contribution.

The existing envelope's Supplement role carries an inline provider payload with
a soft binding to the native entity. Current geometry and common properties stay
authoritative. The provider replays source form and IDs only when the explicit
edit-safety condition permits it. Otherwise it retains the supplement without
replay, including in PaperSpace and existing local block definitions. No native
entity kind or file-contract revision was added for this adapter contribution.
Provider storage versions remain separate from native profile and CBOR mapping.

Focused processor regressions verify physical DWG/DXF restoration of applicable
vertex IDs and refusal of unsafe CAD downloads. Native IFCX/CBOR still retain the
blocked supplement. The [profile 0.15 Explorer integration](architecture/explorer-document-route.md#profile-015--cbor-15-explorer-integration)
selects the official Document/Studio merges. Its exact complete GitHub bundle
passed catalogue, IFC reload, preservation save/reopen, real OPFS-handle
write-failure/fallback/recovery and WebGL text acceptance on 17 December 2026.
All fourteen browser outputs passed strict production WASM readback. The picker
UI was substituted; no OS permission-dialog claim is made. Exact revisions,
CI evidence and limits are recorded in the linked coverage document.
Merged SDK support and published Explorer support remain distinct.

### Joint Explorer qualification with the XREF slice

The profile 0.14 Explorer contribution paired RAY/XLINE preservation with XREF
placement, shared sources and XCLIP. Its combined browser fixture loaded two
nested XREF sources and eight clip filters. Grip editing, undo, redo and
save/reopen retained all eight blocked roots, their owners, records and backings.
Source registration and the three instance transforms matched the input.
See [Explorer PR #38](https://github.com/OpenAEC-Foundation/ifccad/pull/38).

The earlier case packet is retained locally under
`.superpowers/shared-selection-verification/explorer-xref-preservation/`.
Those results keep their original profile and dependency provenance. The next
profile 0.15 candidate jointly qualified IFC-XREF and Polyline2D supplements
through its own exact GitHub-built bundle, including source-backed IFC reload and
blocked supplement ownership in ModelSpace, two PaperSpace layouts and a nested
block. This does not transfer a browser pass to other dependency pairings.
Publication still requires separate authorization.

## Purpose and boundaries

Preservation retains source information a native drawing cannot yet express. Native content remains editable; retained source content carries capture-time restoration requirements. Saving and reopening a drawing must not require a live original CadDocument.

OCDraw and IFCCAD have separate models, schemas and conversion routes. Their cores remain independent of opencadcodec. The adapter interprets source data and restoration evidence; the file codec transports versioned payload bytes. The ceiling is information the source codec actually retains, not arbitrary lossless DWG/DXF exchange.

Preservation is separate from native semantic expansion and external IFC associations. The retired IFCPR package resource is not revived.

## Shared storage in preservation envelope 2

A complete live opaque entity may select a provider root through its source
key and a required storage backing. Its reciprocal record and the opaque
entity retain their drawing identity, ownership and order. The backing is a
subject-free Shared record in the same drawing and source, with the provider
bytes stored once. Inline and backed storage are exclusive. Shared storage
ends at inline bytes, so a backing cycle cannot be valid.

A source context records provenance and can be shared by several packages.
The core validates the storage graph and its native references. The provider
checks the source root key against the package.

Bindings and conditions remain soft. A missing dependency may block
reconstruction while the drawing remains valid. The persistent allocation
counter in each typed domain must exceed both existing IDs and the targets of
retained bindings and conditions, including absent targets. Source handles
inside opaque bytes do not enter native allocation.

These allocation watermarks keep a retained reference to an absent target
from resolving to an unrelated object allocated later. Deletion, reservations
and save/reopen must preserve the allocation history in each typed domain.
Copy, merge and import operations that carry preservation must remap identities
and their references together. See [allocation](../src/ifccad/logical/allocation.rs),
[preservation targets](../src/ifccad/logical/preservation.rs) and
[preservation validation](../src/ifccad/logical/preservation_validation.rs).

The Document adapter stores one package per owning layout or local block
definition. ModelSpace uses DocumentSelection V1, PaperSpace uses V2 and local
block definitions use V3, all carried by preservation envelope 2. It selects
only live opaque roots and carries blocked roots with their original package
through a context-aware save. An archived root in a package does not bring a
deleted entity back. Applied roots are captured again from the current CAD
drawing. The shared envelope was introduced in profile 0.10.0 and CBOR mapping
10 and remains in the active profile.

DocumentSelection captures LINE and MLINE roots with supported dependencies
and can reconstruct an explicit selection into an existing Document. A nested
member belongs to its direct block definition and uses definition coordinates.
INSERT placements retain their current transforms. The IFCCAD adapter uses
this mechanism for MLINE content that lacks native geometry. Preserve the
context returned by `Ifcx::import_ifccad_preserving` with the editable Document
and pass it to `Ifcx::export_ifccad_preserving` when saving. A missing required
dependency blocks restoration while preserving the root, its owner and its
original backing. Saving fails if the owner of retained content is unavailable.

The compact public Explorer checks cover two PaperSpace layouts (18 November
2026) and nested local block definitions (27 November 2026). In the latter,
ordinary QSAVE/download and a fresh Explorer reopen restore A in Inner and
retain B's exact opaque node, record, shared backing and owner. This check uses
the production writer with a host save callback and does not exercise a file
picker or retained filesystem handle. See the
[route qualification](architecture/explorer-document-route.md#shared-mline-preservation)
for publication scope and the separate native DWG/DXF placement regressions.

## Selected design direction

A drawing has one preservation collection with source contexts, independently identified records and an allocation watermark. Records distinguish complete source content, supplements to native content, and shared storage. Categories include entities, objects, tables, drawing/layout state and shared data; all use one envelope.

Each record identifies its source namespace/key, distinguishes codecTyped from codecOpaque, and carries a provider-defined versioned payload. It stores source-reference bindings and predicates with capture-time baselines. Predicate/payload bytes remain opaque to the core.

A complete drawable source entity is represented by an opaque entity with a drawing-wide entity ID, preservation-record reference and exactly representable native common properties: layer, appearance/line-pattern scale and visibility. Its ID participates in ordinary ownership and draw order. Unsupported common values remain in the snapshot without invented defaults; optional native layer/appearance records that distinction. Objects, layout/plot supplements and shared sections have no draw-order position. Opaque entities have no native geometry.

Dependencies point from record to requirement. No persistent reverse dependency lists or mutable validity flags are required. Evaluate actual restoration requirements at export or on demand. A missing/changed soft dependency makes restoration ineligible without erasing the snapshot. Opaque-entity/record links and present native property references remain hard references; ordinary native reference edits must remain structurally consistent.

Unknown provider payloads/predicates survive core read/write unchanged. Unknown core fields and envelope versions retain strict rejection/unsupported-version behavior. An adapter checks required predicates and context rather than trusting a qualified label.

Native values are authoritative. An old complete source record cannot overwrite native edits. Raw DWG reuse requires its source identity/version and original typed guards. Shared AcDs storage may require a section/document bundle including non-entity associations; it cannot be treated as an isolated entity blob by default.

Initial OCDraw JSON transport uses Base64 for byte values and a registered opaque entity stream. The logical model contains bytes, not Base64, arbitrary JSON or CAD runtime objects. Compression, sidecars and chunking are separate future decisions.

Opaque geometry makes complete bounds unavailable, including through nested block occurrences. Such scopes use null bounds with completeness derived from content; unaffected fully native scopes retain strict finite-enclosure rules. Inspection must show the native capability gap.

## First slice and follow-up

The initial OCDraw slice and independent IFCCAD adaptation: snapshot every available CadDocument Spline variant in ModelSpace, PaperSpace and supported local block definitions. No degree, knot, weight, flag or control/fit-point profile filters capture. Preserve all source parameters/common data, expose known common properties natively and retain mixed source order. There is no native spline evaluator, bounds calculation or geometry editing operation.

Capture is opt-in and separate from restoration qualification. Ownership/coordinate context and any residual references must be safely reconstructed for export; unresolved attached objects or raw context may prevent restoration while the full available spline snapshot remains stored. Current native layer/appearance/visibility and line-pattern changes are authoritative, so ordinary layer/default/pattern edits do not automatically invalidate spline parameters. Opaque extra data can have stricter qualified reuse rules.

Simple open cubic splines are initial test fixtures, not an input whitelist. Storage tests cover broad variants/bit patterns; actual DXF/DWG tests compare the direct codec chain with the preservation chain in every supported owner kind. Codec restrictions are reported independently of successful capture.

Original entity DWG records are not included in that typed snapshot. Their omission is reported separately from interpreted semantic retention. Full original/private/shared codec storage remains later work, associated with [acadrust issue #307](https://github.com/hakanaktt/acadrust/issues/307) (formerly opencadcodec #91).

Spline is the first end-to-end pilot for the preservation model. The implemented pilot covers core storage, native common properties, dependencies and restoration evidence, with multiple spline variants and all supported scopes. Keep the codec-specific snapshot implementation isolated and replaceable in its adapter. Broad expansion to other entity families and raw/private/shared codec storage waits for an agreed direction from #91 or a separately approved alternative; a complete upstream implementation is not required to finish the pilot. Integrating it later requires audited payload versioning and continued read support or verified migration for stored pilot snapshots.

IFCCAD adapts the same concepts in a separate profile slice, using its paths, composed attributes and ordered typed layout/block vectors. OCDraw implementation does not establish IFCCAD support or foreign IFCX source-graph writeback.

[Native spline semantics #4](https://github.com/OpenAEC-Foundation/ifccad/issues/4), [irregular typed content #2](https://github.com/OpenAEC-Foundation/ifccad/issues/2), and physical/measurement issues [#3](https://github.com/OpenAEC-Foundation/ifccad/issues/3) / [#6](https://github.com/OpenAEC-Foundation/ifccad/issues/6) retain their independent scope. No measurement or dependency update is authorized by this design.

## Local execution specifications

The complete working specifications are retained locally, outside Git, under docs/superpowers/specs:

- 2026-10-06-preservation-model-design.md: full architectural model, lifecycle, storage and IFCCAD adaptation.
- 2026-10-06-ocdraw-spline-preservation-design.md: full available spline field transport, supported scopes, editable native common properties, restoration conditions, API/codec changes and verification.

These local working documents record the approved design ground and implementation plan; historical proposal/status wording does not override current code and schemas. Exact implemented contracts and verification scope are recorded in the active schemas, candidate conformance and converter coverage.

## Implemented interfaces and evidence

The core exposes OcdrawPreservation with an independent checked record-ID
watermark, DrawingOpaqueEntity, typed targets/bindings/conditions/payloads,
ValidatedOcdraw.preservation()/opaque_entities(), and core-only builder helpers.
Logical byte vectors have no provider runtime, Base64 or arbitrary-JSON fields;
canonical Base64 belongs only to the JSON mapping. Scope lists retain mixed order.

Capture remains opt-in through OcdrawPreservationCapture::SupportedTyped;
RestoreSupported is the export default. Current native properties are
authoritative. Actual missing/unqualified source context receives independent
restoration evidence, and Reject still refuses actual omitted live content.
Unknown provider bytes and soft missing/cyclic dependencies remain transportable.

The [spline snapshot contract](../legacy/ocdraw/crates/ocdraw-convert/docs/SPLINE-SNAPSHOT-V1.md)
records every public field, payload shape, mandatory predicates, known typed
reference rebinding, omitted raw records, and the actual DXF/AC1032 DWG matrix.
Library-only CadDocument inputs use cadDocument provenance; the file inspector
records the explicitly known DXF/DWG origin and version before core encoding.

The inspector's Spline-brongegevens bewaren option applies to the IFCCAD
CAD route. It reports opaque counts, source provenance, unavailable bounds and
separate capture/restoration evidence. The CLI supports --preserve-splines for
cad/export-cad. Native opening and IFCCAD conversion do not require this option.
## Implemented IFCCAD spline pilot

This is the active route. The earlier OCDraw pilot above records historical
architecture and qualification; it does not establish current IFCCAD coverage.
The authoritative serialized contract is the
[IFCCAD profile](../schemas/ifccad/experimental-contract-0.15.0.md), with current
conversion limits in the converter's
[FROM-CAD](../legacy/ifccad-convert/reference/crates/ifccad-convert/docs/FROM-CAD-COVERAGE.md) and
[TO-CAD](../legacy/ifccad-convert/reference/crates/ifccad-convert/docs/TO-CAD-COVERAGE.md) inventories.

The independent IFCCAD pilot verifies all supported owners, nested/unused block
definitions, optional exact common state, unknown-provider storage, uint64
identities/counters, atomic composition, bounds incompleteness and clip rules.
Restoration tests recheck source/context/reference requirements after durable
storage, including Paper5inch=127mm equivalence and change/reversion of coordinate
meaning. Eight native-edit cases exercise actual DXF/AC1032 DWG restoration
against independent control-point oracles; create-new filesystem coverage saves,
reopens and restores to a fresh DWG. See
[capture](../legacy/ifccad-convert/reference/crates/ifccad-convert/tests/spline_capture.rs),
[restore](../legacy/ifccad-convert/reference/crates/ifccad-convert/tests/spline_restore.rs),
[native-edit exchange](../legacy/ifccad-convert/reference/crates/ifccad-convert/tests/spline_edit_exchange.rs) and
[record-order](../legacy/ifccad-convert/reference/crates/ifccad-convert/tests/spline_record_order.rs) tests.

The 2026-10-07 delivery checkpoint used codec `063c106` plus the explicit
viewport-off repair. It recorded 772 passing Rust tests, one existing ignored
test, 68 passing browser tests with four skips, and release-WASM/smoke checks.
Review was by the author, without a separate reviewer. A wrapper temporary-path
denial was resolved using the existing matching wasm-bindgen 0.2.129; source
dependency selection was unchanged. This is historical scoped evidence, not a
fresh verification result. Selected execution material remains in the ignored
`.superpowers/worktree-archives/ifccad-spline-preservation/` task archive.
The old fit-only DXF parameterization limitation was subsequently requalified
as described below; no size/performance measurement is implied.

### IFCCAD mapping and restoration conditions

IFCCAD owns its envelopes, paths, validation and restore predicates. Its ordered
owner vectors contain `IfccadEntity::Native(IfccadNativeEntity)` or
`IfccadEntity::Opaque(IfccadOpaqueEntity)`. Strong required native properties stay
on the native variant. Opaque layer and the complete appearance/scale bundle
are optional; visibility remains independently editable. No geometry/default
layer/appearance is invented. The codec-only `cad-preservation` companion shares
only the audited opencadcodec byte DTO with both converters. Existing spline
payload v2/ab2eecd/063c106 and v1/fe69506 bytes remain compatible. Current
capture uses v3/325fa98 with explicit R12 common metadata; unqualified R12
viewport context remains preserved and blocks typed restoration.

The IFCX mapping uses `ifccad::opaqueEntity`, `ifccad::preservation` and
`ifccad::preservationRecord`; see the active IFCCAD experimental contract.
The record watermark lives in `IfccadIdCounters`, independently of entity IDs.
The IFCX reader canonicalizes the typed record collection by ascending numeric
record ID, independently of graph node and `children` member order. This does
not change opaque-entity draw order, record contents, IDs or watermarks. Strict
encoding still compares the complete reread document with the canonical input;
graph-aware CAD export keeps this encoding check before source-graph comparison.
Unknown provider bytes and soft missing/cyclic dependencies remain transportable.
Complete live records match their opaque subjects; detached archives have no
export obligation. The original IFCX graph stays immutable, and graph-aware CAD
conversion still diagnoses independent foreign information.

IFCCAD predicate version 1 names are `openaec.ifccad.splineEntityBinding`,
`openaec.ifccad.splineCoordinateContext` and
`openaec.ifccad.sourceReferenceBinding`. Entity baselines retain the complete
record and owner paths. Model/block meaning uses the drawing unit; blocks also
check insertion unit. Paper meaning is the exact reduced rational metres per
coordinate from effective plot mapping. Unknown is explicit. Equivalent mappings
remain eligible, changed meaning refuses, and reverting restores eligibility.
Renames, draw-order edits, block base/instance transforms and common-property
edits do not refresh baselines. Bounds distinguish Empty/Complete/Unavailable;
opaque-only children never use the empty-block origin fallback. Dormant same-owner
exclusive opaque clips are legal; active opaque clip boundaries are rejected.

Known source references bind through actual allocated CAD targets, including
forward typed XDATA handles. Inherited ByLayer/ByBlock handles use Drawing-role
bindings with provider source keys `byLayer:<hex>`/`byBlock:<hex>`; this avoids
inventing ordinary native pattern IDs for codec scaffold tables. Unresolved or
changed required bindings and unsupported attached/raw/application context refuse
restoration while keeping source bytes. No provider registry, generic SCC restore,
raw source record replay or native spline evaluator is added.

Library capture defaults to Disabled; RestoreSupported is the export default,
with explicit Skip and located loss under Allow/Reject. The explorer forwards its
CAD-input preservation choice through IFCCAD. Its inspector shows
opaque records and separately captured/restored evidence, plus unassessed geometry.
CLI CAD-input commands accept `--drawing-format ifccad` and
`--preserve-splines`; default is IFCCAD. Old OCDraw choices/files report `OCDRAW_PARKED`.

On the 2026-10-08 pin ab2eecd, Uniform/SquareRoot fit-only parameterization
survives snapshot storage, typed restoration and the qualified DXF/DWG routes;
merged [codec PR #99](https://github.com/HakanSeven12/opencadcodec/pull/99) supplies
correct DXF knot parameterization/frame/creation flags. The former 063c106 DXF
limitation is now requalified by physical readback tests. Both routes still
report `TARGET_CODEC_SPLINE_PARAMETERIZATION_LOSS` if an actual target mismatch
is observed. Bounds/numeric evidence remain incomplete for opaque geometry even
when its parameters restore. Audited older payload-v2/v1 bytes retain their
recorded provider revision and stay readable/restorable after the pin update.


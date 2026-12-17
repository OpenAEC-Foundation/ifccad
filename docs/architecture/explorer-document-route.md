# Explorer Document migration coverage

## Profile 0.15 / CBOR 15 Explorer integration

The qualified Explorer integration uses official Document
`702f37af49dfc73f7c89e1feaf29222bb384b861` (merged Document [#41](https://github.com/HakanSeven12/opencaddocument/pull/41)),
codec `a250a04e55413ada173b854286eb86e6812d3a50` and Studio
`0d174419993fa39a7f68de5d0df8387eb73c870e` (merged Studio [#4998](https://github.com/HakanSeven12/OpenCADStudio/pull/4998)).
The official Studio combination passed all thirteen PR checks; its tested tree
matches the maintainer merge. [Explorer CI49866018457](https://github.com/OpenAEC-Foundation/ifccad/actions/runs/49866018457)
passed on head `49494492`, tested merge `27476f37`. On 17 December 2026 its exact
complete GitHub bundle passed background-browser catalogue and source-picture
checks, IFC reload/dimension continuity, IFCX/CBOR save/reopen with A restored
and blocked B retained in its own ModelSpace, PaperSpace or nested definition,
and real OPFS-handle write-failure/fallback/recovery with edit/grip/undo/redo.
The picker UI was substituted; this is not an OS permission-dialog test.
All fourteen saved outputs passed strict production WASM readback. House floor
plan text and dimensions were also visually checked on a real WebGL2 context.
The explicit WebGL patch
keeps standalone overlay glyphs on the packed-wire path without changing the
native shared-overlay branch; it is tied to this exact Studio revision.

The host native reader is `09cbd01e`; the processor uses workspace core
`eba492a8`, whose model, schema and conformance contents are identical. Both
implement the already published profile 0.15 / CBOR 15. No file contract changes
are part of this integration. The following earlier browser results keep their
original pins and are not silently attributed to the new official combination.

Document exposes placed IFC source identities through the owning context and
reserves classic POLYLINE children during construction of a fresh native import.
The checked allocator reserves those identities before other native families are
constructed. Arbitrary existing-document reconstruction retains the complete
handle census and its unsupported-carrier refusals. The codec's independent
multiline-census repair is tracked in [#1397](https://github.com/hakanaktt/acadrust/pull/1397);
the current official codec includes its merge. Earlier codec pins below do not.

The built-in catalogue keeps XREF, IFC XREF and the classic supplement beside its
existing entity examples, with explicit bundled source IDs. Native IFC recipes
and packets are retained offline; actual visible projection requires its source.
The Studio candidate consumes explicitly selected IFC bytes from the tab-owned
resource, without a process-global filename binding. Both save notices and the
handle-only dimension notice group with occurrence counts; raw diagnostics remain.

The preceding fork pairing (Document `e0f0d999`, codec `1b80f976`, Studio
`1ab9f51d`) passed [Explorer CI run 49778635786](https://github.com/OpenAEC-Foundation/ifccad/actions/runs/49778635786)
on 16 December 2026: native audit/format/strict Clippy/workspace tests, processor
WASM with physical CAD readback, matching app/worker production build and complete
packaged-release checks. The source head is `14463134`; the tested merge and
browser bundle are `d008ce8a3328d6686f6ffc4f84188741603e9117`. The host uses Rust
1.100.1 and the processor 1.98.0. Document's final platform, Clippy and WASM suites
also passed. Studio's separate PR CI remains authoritative for its platform gates;
its later `aab1760b` changes only an excluded test module, not this production bundle.

Background-browser acceptance used that exact GitHub artifact. The catalogue has
only its established catalogue and house menu entries; the DWG floor plan and two
IFC walls load inside their cards. Saving and fresh reopening retains the authored
source identities, IFC recipe/continuity packet and classic Polyline2D vertex IDs
17/0/23 and thickness. Source-backed IFC reload retains the dimension anchors and
coexists with supplements through IFCX and CBOR. Four owner cases cover ModelSpace,
two PaperSpace layouts and a nested block: A restores and blocked B retains its
exact supplement, current native data and original owner after save/reopen.

A real OPFS handle and exclusive write lock exercised failed in-place saving,
download fallback, retained tab/context, recovery and fresh reopening. A source
edit and grip operation with undo/redo retain source IDs and current values. The
picker UI was substituted; this is not an OS permission-dialog test. Visible save
notices group four classic occurrences and two handle-only dimension occurrences.
All fourteen accepted browser outputs pass strict readback through the artifact's
production WASM reader. The development viewer now serves this verified artifact;
no public deployment or release is implied. Earlier bundle and profile 0.14
results below retain their original source pins.

Ordinary classic Polyline2D uses native editable planar geometry plus a provider
supplement for source form and vertex IDs. Current geometry and common properties
remain authoritative. A failed edit-safety condition blocks replay and retains
the supplement on its original owner. The stateless CAD download refuses such
blocked supplements; the preserving host session retains them across native saves.

IFC-XREF inspection links a placement to its definition, view and STEP source.
Its source picker accepts `.ifc`; source selection binds session bytes without
rewriting the authored location. An offline native file carries its saved view
and continuity packet. Source reconstruction, reload, dimension continuity and
preservation coexistence require the actual host tests; inspector navigation
alone does not qualify those flows.

The selected codec audit found no carrier-field changes for LINE, MLINE,
Polyline2D or LWPolyline. The INSERT change is an API refactor. The newly exposed
current plot-style handle is not mapped as a drawing default; physical MTEXT
frame-record layout and retained paragraph codes do not expand semantic coverage.
New proxy/civil APIs are outside this contribution. This bounded audit is not a
claim that every public codec field is represented in IFCCAD.

## IFC XREF development pair for profile 0.15.0 / CBOR 15

The native draft stores a shared STEP-IFC source, a downward plan recipe and
the OCS definition and comparison packet. Document maps direct Model INSERTs,
their native placement and XCLIP, and line-based DIMASSOC points. It recreates
the comparison XRecord on the destination block handle. The packet and its
source line handles survive that reassignment. The current public Explorer
pins still select the 0.14 contract. The 0.15 browser processor and embedded
host qualify together after the paired Document and Studio pins are available.
See the [IFC XREF storage rules](../external-sources.md#ifc-sources-and-placed-views-in-draft-0150).

## Official profile 0.14.0 / CBOR 14 integration

The processor and embedded host use Document
`2b9c8db176d2c5145f3eebc1358a75ab90df0cd1` and acadrust
`a5276862ad93bd522ed52679bb3f2974e3b2985b`. The embedded host uses Studio
`v2026.49` at `b261dd3cec12fae011c9560deeac9fa09ecbc1a7`, which includes
the instance-clip and official Document pin merges. The host's native reader
pins the [published profile 0.14 contract](../releases.md#staging-a-native-contract-before-explorer).
The processor uses the workspace implementation of the same contract.

The following paragraphs record the preceding development evidence.

Slice C adds the shared [instance clip](../instance-clips.md) to ordinary block
instances and XREFs, including Model, Paper and local block definitions. The
development pair uses Document `989edce2`, codec `4ea7a27d` and Studio `4638f90f6`,
with explicit local native/Document source overrides. Those bases are not
publication pins for the new implementation. The earlier profile13 development
pair was fully tested and visually reviewed. The profile14/current-main local
pair passed the native full gate (742tests,4ignored), all six Document host and
two WASM configurations, and198JavaScript tests (5packaged-host skips).
Public pins and the downstream application CI are separately qualified.

Document maps the owned SpatialFilter graph, the known inverted XRecord
sections, the two CAD transforms and signed depths in both directions. Broken
or unsupported clip data produces a localized diagnostic rather than an
unclipped occurrence. Unchanged native parameterization survives through the
editing session; current edited, disabled or deleted filters take precedence.
The inspector lists clip data without resolving external files, including
instances in unused local definitions. Bounds remain conservative.

Focused production-reader, physical DWG/DXF, session-save and inspector tests
are recorded locally. The desktop smoke covers grip/history, independent clips,
source refresh and fresh-process opening with and without the source. Imported
source clips use the existing owned-object copying kernel; source bodies stay
outside native root saves. Earlier local qualification completed on 4 December 2026:
the native full gate, all six Document host configurations and two WASM checks,
the Studio workspace tests and joint app/worker WASM check, and the JavaScript
regressions passed. The earlier isolated WASM-only PlotMsg import correction
is superseded by the current upstream's fully qualified expression and is
absent from the new contribution. Those historical passes do not qualify the
changed identifiers/dependencies. Exact source/configuration identities and
new results are retained in the local task record.
Official downstream pins, the combined Explorer bundle and release integration
remain subsequent steps. This development state does not qualify a new Explorer
deployment or full3D volume rendering.

The merged Document RAY/XLINE preservation contribution joins the final
Explorer integration. Preservation envelope2 and provider payload versions
remain unchanged; the reader/writer now uses profile14/CBOR14. Freeze processor
and embedded host together after official pins are ready, with separate
preservation, XREF/XCLIP and coexistence checks. See the
[joint qualification decision](../preservation.md#joint-explorer-qualification-with-the-xref-slice).

## Published placement-A boundary and subsequent profile14 draft

Slice A stages native contract `207a5ad6` on main. Its official downstream
merges are Document #33 (`e944adc8`) and Studio #3774 (`9274eedf`), using
canonical codec `f1f7a8b4`. Public OCS v2026.48 distributes that profile13
placement contract through Document `8f6f3c74`. Subsequent shared-source and
instance-clip extensions use the new profile14 draft, whose current development
pair is recorded above. Public Explorer and the released IFCCAD2026.48.0 contract
remain profile 0.12.0 / CBOR 12.

The new native transform reuses BlockInstance semantics, with signed finite
nonzero XYZ scale, owner frame and rotation in radians. It maps to CAD INSERT
OCS through the ordinary block placement helpers. XREFs in Model, Paper layouts
and local blocks share drawing-local sources. Native preserving saves retain
IDs; CAD Attach/Overlay aliases are separate definitions without native context.
FileDepList emits one identity record per native source, counting all owners.
Loaded dependent definitions remain session-only. Source Paper does not travel.
Inspector enumeration includes unused local definitions and both Paper owners.
Document's existing numerical assessment remains unassessed; this does not add
a general world-error proof for externally loaded geometry or affine edits.

Codec public-model changes since the released pair include SurfaceRoundTrip,
OLE envelope corners and Civil extensions. INSERT's model is unchanged; physical
XREF tests target the selected codec. This contribution does not qualify those
unrelated new model families or silently extend their conversion coverage.

Slice B brings SHX/font files, CTB/STB and table files into the shared source
registry, while keeping consumer identities and raw unknown adapter connections
separate. It is work in the same unpublished contract. Focused native JSON/CBOR
and optional transport, Document file-consumer and physical CAD regressions,
and viewer resource-inspection checks are recorded locally. The explicit local
pair passed the native workspace gate, Document's six native/two WASM
configurations, the app/worker WASM type check and GUI source-edit/grip/history/
fresh-process readback. The Studio workspace retains the three historical
PDF/OLE failures; its result is not described as fully green. Public Explorer,
official B pins and final combined release qualification remain pending. No
standalone slice-A release or public Explorer deployment is planned.

Native source retention is qualified through GUI open/save with an
`IfccadSession`. The legacy headless `open` in the selected Studio base uses a
stateless drawing read and does not install that context. Its graphic/editing
results do not prove native registry/identity retention. This existing host
boundary is recorded separately from the shared file-source mapping.


## XREF development pair (profile 0.12.0 / CBOR 12)

The nesting/overlay candidate layers local changes on native `cd79dfc8`,
Document `f274f370`, canonical codec `14f7da10` and Studio `1c7627aa`.
The exact pair is recorded in `format-explorer/ocs-source.json`, its frozen host
patch and lockfile, with explicit development overrides. These base revisions
alone do not contain nesting/overlay support. Local qualification is recorded
separately from upstream review, publication and deployment.

All three typed sources retain identity, location, unit/base and O/X/Y through
native context-aware saving. New DXF/IFCCAD attachments require an opened native
host. IFCCAD sources use strict JSON/CBOR reading, native origin/unit and no
invented GUID. Placed nested Attach references expand through the common host
traversal; nested Overlays are excluded. The active resource chain cuts only the
closing cycle edge. Browser choices are scoped to their owner resource, with
explicit reuse for shared resources and references to the current drawing.
The existing preserving import also supplies Explorer's temporary preview.
Stateless CAD conversion and host CAD saves reject typed non-DWG sources even
with a DWG filename. There is no automatic source conversion or embedding.
Source selection, per-tab byte registration and failed-reload retention use the
shared XREF flow. The Document wire shape is unchanged: worker protocol 7 stays.

Local qualification completed on 24 November 2026: the native full gate,
Document's six native configurations and two WASM checks, Studio's workspace
tests, production processor/host WASM builds, and frontend tests passed on the
explicit development pair. Desktop smoke covered shared descendant editing,
automatic refresh, reference grip/undo/redo, cycle introduction/repair, offline
native saving and physical DWG root-only saving. Hidden browser smoke covered
owner/tab isolation, shared CBOR source reuse, cycle cuts, reload, CAD-export
refusal and the actual protocol-7 DWG worker.

The local Studio workspace pass includes a separate test-only correction to
its upstream undo-record guard: `UnsavedDialogSave` is treated like existing
save actions when only view/scale metadata is prepared. This correction is
kept separate from the frozen runtime contribution. Upstream Clippy still
reports the unchanged `approx_constant` at `ocs_geom/src/geom2d/intersect.rs:603`.
Headless Edge also reports a WebGL `NOPERSPECTIVE_QUALIFIER` shader diagnostic
with a plain drawing containing no XREFs. The same diagnostic occurs in the
XREF smoke; browser source semantics pass, but pristine browser rendering and
production deployment are not claimed. Desktop dependent graphics were checked
before and after editing. User visual review and repository/publication actions
remain separate stages.


### Historical first-slice qualification

The local first-slice candidate pairs native base `02a415fa` with Document
`353bdef5` and codec `13f16ebc`, each with the explicit XREF development patch.
It maps drawing-local DWG source definitions and Model attachments in both
directions. Relative URI, `file:` URI and search filename preserve their lookup
meaning. Context-aware native saving retains source/entity IDs, URI spelling
and optional expected FingerprintGUID. DWG FileDepList carries expected source
identity; DXF follows the existing GUID-loss policy without a new warning.

The local candidate passed the native full gate and Zstd checks, all six
Document configurations and the codec's five native CI configurations. The
compact synthetic review project has strict native and physical CAD readback.
The actual desktop host passed source edit, grip, undo/redo and fresh-process
offline save. The hidden Explorer passed explicit source choice, two-document
isolation, GUID warning, targeted reload and physical CAD download readback;
the module worker passed protocol 7 and source-GUID transfer. The source line
was also visually inspected in the actual browser canvas.

LibreDWG geometry/header checks are paired with an independent literal ODA
FileDepList parser because of identified reader limitations. An AutoCAD-authored
known-GUID fixture remains separate qualification; this is no AutoCAD
certification. The currently published Explorer pins below are historical
deployment evidence. See [external sources](../external-sources.md) for the
native contract and the later source-format, graph and packaging slices.

The active browser route is CAD → opencaddocument Document → logical
IfccadDocument → production core IFCX writer/reader. Export reverses the typed
mapping before optional CAD serialization/readback. The core never imports a CAD
runtime. Browser and CLI use explicit `document_*` viewer entry points. The old viewer
conversion APIs and CAD helpers have been retired; native validation and source
inspection remain core-only. The browser dependency audit rejects any dependency
on `ifccad-convert` or its reference codec.

| Claim | New active route | Boundary |
| --- | --- | --- |
| Native/source validation | Production core, unchanged | Rendering is independent |
| Native bytes/fragments/composition | Original JSON retained | CAD generations are generated source; binary is decoded projection |
| Compact storage | Core CBOR/Zstd + strict readback | Binary excludes foreign IFCX data |
| CAD semantic mapping | Shared Studio mapping and upstream losses | Coverage differs from reference converter |
| Located losses | Original messages/optional handles retained | Most upstream losses are aggregated and unlocated |
| Reader recovery | Backend-default read and notifications | No reference dictionary audit or entity-local recovery qualification |
| Numerical accuracy | No automatic parameter quantization; runtime error bounds unassessed | No old tolerance intervals, hard-error bounds or numeric guarantees |
| Native spline exchange | Official pins, profile 0.8.0 / CBOR 8 | Standalone control and fit definitions, Hatch edges and Paper spline clip references use typed conversion. Coverage depends on the physical target. |
| Partial opening | Unavailable | Explicit requests rejected |
| Reject policy | Spline export preflight only | The separate spline policy refuses detected spline losses before CAD write. Drawing-wide rejection remains unavailable. |
| Physical CAD readback | Real reader/version check + strict native projection | Entity kinds/counts only; complete semantic fidelity unassessed |
| IFCX host selection | Explicit typed import maps, exact owner/layout and current session checks | No physical serialization/readback needed; excludes shared block contents |
| Host rendering | Unassessed | Known foundation dimension-text observation remains unresolved |

The [pinned mapping](https://github.com/HakanSeven12/opencaddocument/blob/8a31478370c1b877c7bcb42c5298d033354ad4e4/docs/ifcx-numerics.md)
writes directly calculated placement origins/axes and derived binary64 values
without automatic `snap`, `settle` or OCS-parameter quantization. Representable
signed INSERT scales are retained; setter substitutions are diagnosed rather
than silently changing magnitude or handedness. Dimension pictures use shared
frame validity and finite arithmetic, without the former residual/extent budget.
This removes avoidable quantization; binary64 rounding, overflow, unsupported
content and diagnostic coverage remain separate limitations. Upstream's bounded
3D/nested/unit/transport regression budgets are test-specific evidence, not
runtime tolerances or general source-to-native error certificates. Explorer's
tilted-circle regression checks actual DXF import, strict production native
readback and CAD export/readback without borrowing the archived converter's proof.

Stored entity families and core inspection have not changed. The shared mapping
covers tables, blocks, paper layouts/viewports, workspace, primitive/path/text,
Hatch, SOLID/TRACE and supported Dimensions/pictures within its own qualified
profiles. This table does not assert parity with the reference converter's
source-detail audits, graphics eligibility, association handling, color identity,
polyline width dependencies, Hatch file restrictions or physical setter checks.
Those old contracts remain reference contracts, never implicit new-route claims.
The new route suppresses reference export preflights instead of attributing their
codec qualification to another codec. Actual upstream notices/losses are shown.

For standalone splines with both definitions the DWG route prepares the
control-point record and reports omitted fit data. DXF can carry both
definitions. The compact periodic mapping expands to an exact full binary64
basis only when each derived knot is representable. An already clamped basis
retains its points and knots. Hatch edge fit data is version-dependent.
Active viewport clips retain the boundary reference and require proof over
the whole spline.

Stored fit data describes the current definition. The editor owns changes to
that data, feedback and Undo. A picture supplied by Document, including one
stored by Studio, is carried as independent presentation data. Leader source
points remain separate from supplied pictures and from curve reconstruction.

Preview consumes the exact validated snapshot supplied by opening. IFCX download
uses that snapshot too. Downloads do not reconvert the original CAD; output-only
settings do not replace inspected native content. Original/dirty generated Studio
tabs survive replacement. The host receives real `.ifcx` bytes and imports them
internally into Document. Native validity, conversion losses, numerical proof,
physical CAD readback and host rendering remain distinct claims.

Dependencies are recorded in `format-explorer/ocs-source.json`. Explorer adopts
the official [Document PR #7 merge](https://github.com/HakanSeven12/opencaddocument/pull/7),
`e6135a72ec46046cd23a84df1b13c8b4fe9541f2`, including upstream PRs #4/#5/#6.
It adds the seven remaining ordinary Dimension kinds. Its
[coverage contract](https://github.com/HakanSeven12/opencaddocument/blob/e6135a72ec46046cd23a84df1b13c8b4fe9541f2/docs/ifcx-dimension-kinds.md)
records qualified cases and explicit losses. CAD review of sample_AC1032 and a
nine-kind gallery was accepted by the user; that does not certify all host rendering.
This revision includes PR #7's line endpoint-identity correction: both roles
on the same source line retain distinct endpoints during Studio refresh.
Studio's grip/undo picture history remains a separate
[editing investigation](../dimension/editing-investigation-2026-10-29.md).

Studio base `fae5629888b0c16f820a8a176906a38508fa2a2b` is built with explicit
Document overrides in its main, save, worker and plugin API manifests. Both host
and Explorer select codec `75dd8f5cd3b5dd2c56d9c9d4e8c14b816d31d68d`; the host
selects native core `bce9da06a8e1684e86e35f0302e3870141e6f9f9`. Explorer's
workspace-root patch unifies the typed core with this checkout. Studio selects
matching kernel `faf2ee7ef3000ed65692cf8a65c134461ca06288` and graph
`5e4dc20c50d1280bed312598fb757ecf71513b54` through its frozen lockfile.
The reader requires profile 0.2.0/CBOR2. The host's development core pin has
identical model/IO, schema and conformance sources to native release 2026.44.1;
its earlier package version does not make it the published 2026.44.0 reader.
The native release tag and artifacts remain unchanged by this application update.

The Document merge changes only dependency manifests/lock relative to the
reviewed PR revision `4723b0e`. The codec update also exposes additional header
settings. Explorer supplements upstream losses for nondefault values of
dimension text direction, alternate factors/suffixes, shadow mode, orthographic
UCS origins, legacy dimension fitting/units, UNITMODE, Paper UCS base and the
current dimension text/line-style names, which the mapping does not carry as
drawing defaults. Both input and physical readback use the same diagnostic.
Codec maintenance/context framing flags are transport state; parsed MText end
properties are derived from existing content consumed by the shared formatting
parser. New Arch classes and unsupported spline/context families remain outside
the native conversion profile; adopting a codec does not add native semantics.

`crates/viewer/tests/document_examples.rs` checks strict physical DWG/DXF
roundtrips of the entity catalogue and house: all nine catalogue kinds,
measurement values, owner names, units and presence of saved pictures. Its
explicit external-practice check exercises sample_AC1032's eleven dimensions;
set `IFCCAD_REVIEW_SAMPLE_DWG` and run that ignored test deliberately. These
fixture budgets and saved-picture presence are not visual equivalence or a
general numerical accuracy certificate.

`scripts/prepare_explorer_ocs.py` applies the overrides and frozen host lockfile.
The host cache identity includes those inputs, workflow/build configuration and
Studio revision. `IFCCAD-BUILD.json` records the actual main/worker assets and
resolved dependency identities. Reused bundles are checked against this record;
the Explorer build rejects mismatched reader pins or asset hashes. Explorer WASM
is rebuilt separately. Exact host selection still requires successful host-side
selection confirmation. Package-name agreement alone is insufficient evidence.

The [retired viewer route](retired-viewer-converter.md) records removed APIs,
helpers and route-specific tests, retained native core coverage, and recovery
of the former reference implementation from Git history.

Native release 2026.44.1 uses logical profile 0.2.0 and CBOR mapping 2;
Zstd framing stays at 1 with inner mapping 2. This dependency adoption does not
advance the native format or create another native release.
Open issues #4 (splines), #12/#18 (accuracy), #20
(evaluation API) and #6 (encoding research) overlap in evidence boundaries and
remain separate work. No automatic size/exchange measurement is authorized.

## Extrusion source pins and native-only release — 2 November 2026

Native source alpha 2026.45.0 publishes profile 0.3.0 / CBOR mapping 3, optional
Zstd transport 1. Its initial Explorer integration selected official Document PR #8 merge
`28f1ad1214816e6b5c21162b732df0604bdf38bd`, codec
`0a5542baa6052a2b07fc700b7ba041549650a997`, and compatible host core
`07e1ef1c4e975afcab0a07012bed8a82a56202cb`. These exact source pins replace the
sibling development patch. The codec adoption was audited against 75dd8f5;
primitive/width fields are unchanged. New dictionaries/group helpers, ACIS
explode/surface fixes, DWG sharding/size fixes, named plot-style handles, MText
attachment precedence and malformed Hatch handling do not expand claimed
conversion coverage. See the [extrusion contract](../geometry/extrusion-thickness.md).

The user accepted the synthetic native/DWG/DXF control files and the separate
local Explorer preview, including explicit classic POLYLINE width-dependency
losses. Native Defaulted widths remain exact in native storage; CAD output
materialization is diagnosed. The catalogue primitives have thickness 15 mm and
base Z=0. The separate gallery remains local review material, not a shipped
example. The initial host lacked the Circle/Arc display fix from
[OCS #2361](https://github.com/HakanSeven12/OpenCADStudio/issues/2361); the current
upstream set below supersedes these application pins.

The native attached artifacts exclude applications. The separately authorized
Explorer update includes signed-thickness inspection and is built and deployed
through its own checked browser/host pipeline. General rendering and editing-history
fidelity remain unassessed beyond the recorded bounded local smoke.

The host kernel pin 3a77b22 aligns its codec with Document. Compared with
faf2ee7, it also includes the upstream periodic-rim seam fix in B-rep meshing;
this dependency adoption does not claim additional native CAD coverage.

## Current upstream Explorer set — 2 November 2026

The separate Explorer follow-up selects OCS 2026.44 source
`3d2c1bf45a836959865e0a9ec18bbec606d29a11`, Document
`3a3676b12e824292bcf46b29f4eaf02d9264c3a4`, codec
`ef27529c868a81bac0872e9260f597a2c6f85665` and kernel
`b2656bdbd4ac4c2c66043d52ad91e9e5f23106d2`. Host native core remains compatible
07e1ef1. These are the current main revisions inspected for this update, frozen
rather than followed automatically. Native release/tag/assets 2026.45.0 are not
replaced or republished by this application update.

OCS includes circle/arc extrusion wire fix 4a637fdbe for closed issue #2361. The
previous fae56298 host lacked it. Qualification must exercise the actual new
host preview, not infer a rendering pass from the Document thickness values.

Compared with the PR #8 merge, Document only advances its codec pin. The codec retains
primitive/width model fields and fixes serialized CAD groups, including existing
Dimension flip flags (already mapped both ways) and MText column transport for
older DWG through existing column semantics. TABLE override helpers do not add
native TABLE coverage. ProxyObject.dxf_data is outside the active opaque capture/
restoration coverage; preservation remains unavailable. The kernel bounds the
finest B-rep mesh retry and adjusts centerline selection/span behavior. These do
not introduce native annotation contexts, new file semantics or general editing
fidelity. Existing conversion losses/assessment limits remain applicable.

## Annotation development candidate

The native/browser candidate is based on native main `908aed6b` and selects
Document development commit `6fcede024604a91a8490bafaf7e2b99467eca7aa`
from `BjornFidder/opencaddocument`. An explicit root Cargo patch selects
`BjornFidder/opencadcodec` commit `4018037daf8fd3e40aa1aa6455b80232849a2756`,
based on upstream `7e7940f6fb17419629958ceeb79dfbd2d954dabb` with the HatchView
soft-pointer correction. These are public development revisions, not releases.
The workspace substitutes its native core for Document's native dependency,
maintaining one model identity without local source-path patches.

The codec advancement adds TABLE/Field roundtrip support and fixes R12 deleted
entries and DIMASSOC intersection serialization. It does not change the selected
annotation fields; new TableTemplate/field semantics remain outside native
conversion coverage. No additional entity families are claimed.

The accepted local embedded-host bundle predates this rebase and retains its own
recorded source/configuration and asset hashes. The current host metadata and
frozen lock still require coordinated integration before production deployment;
the native gate does not qualify that separate host build.

The local annotation contribution targets unpublished profile 0.4.0 and CBOR
mapping 4; it has not advanced Explorer's deployed dependencies. The paired
shared Document/codec development route currently verifies unused named scales,
Text/MText saved contexts and Dimension sizing intent through strict native
readback and physical DWG/ASCII DXF/binary DXF. Equal numeric scale ratios retain
separate identities; explicit disabled object markers retain saved contexts;
nonempty memberships imply enabled only when an object marker is absent.
Text coordinates are converted through the entity frame, including oblique
placements. MText context direction magnitude and XYZ values are retained.
Derived context text extents are not a complete rendered enclosure. Object and definition paper-orientation markers are retained independently,
including disabled intent and explicit object Fixed. Dormant
column heights without a CAD file field and incompatible style flag/sizing
combinations produce explicit diagnostics. The user accepted grouped review files and the local catalogue. The final native
workspace audit, fmt, Clippy and tests pass on the pinned development pair; the
Explorer dependency guard and frontend tests also pass. This is source-candidate
qualification, not a native release or production Explorer deployment.


The local annotation candidate also maps Hatch scale and view collections as
separate saved records, preserving repeated/null targets and independent defaults.
Bounded named VIEW cameras and model-window/Paper-viewport targets retain identity.
Block references retain context WCS positions, rotations and signed XYZ scales;
canonical base transforms remain independent. Native inherited mode with nonempty
memberships materializes its current effective CAD bool with an explicit loss of
future inheritance. Independent context planes are refused. Hatch local-context
boundary source IDs have no CAD context handle field and diagnose that loss.
All nine Dimension kinds now retain contextual XYZ points, dormant layout hints
and independent pictures through physical CAD and strict native readback.
ArcLength uses the Angular context mapping under the accepted SDK-based assumption;
an independently authored multi-scale ArcLength source remains unavailable.

Saved drawing/layout policies retain explicit false and absence separately:
ANNOTATIVEDWG and MSLTSCALE use AcDbVariableDictionary DICTIONARYVAR records;
Model CANNOSCALE and ANNOALLVISIBLE are independent of Paper AcadAnnoAV visibility.
Paper current scale uses the unique overall ID1 viewport, rather than LAYOUT's
active floating viewport. Floating viewport ASDK_XREC_ANNOTATION_SCALE_INFO and
named VIEW ADSK_XREC_VTR_ANNOSCALE_DATA retain separate scale choices. Model VPORT
windows share Model's scale. Small independent BricsCAD source files prove both
ANNOTATIVEDWG values; the setting is not a ModelSpace BTR annotation marker.
Nonzero MText context layout-extents caches are omitted with an explicit diagnostic;
saved rectangles and columns remain semantic state. The native candidate passes its full gate; official Document adoption and host
build/deployment qualification remain subsequent integration steps.

## Combined annotation/resource release 2026.45.1

The resource contribution builds on native annotation basis `100deb04`. The
viewer pins Document resource commit
`47031369d9d2bf8b192c508e31e772b41bb2b990`, with unchanged codec `4018037d`.
Document pins native resource commit `0e8f5e6175c236f0bbef6466da7dd1aff5834045`;
the workspace uses its own identical native core model. No local dependency
path override is required. The selected official Document PR #11 merge is source-tree-identical to the
accepted resource head 044bfcb7. Codec4018037d remains explicitly qualified
through its existing fork URL, retaining one Document/kernel model. Later
Document main and codec changes are outside this adoption.
Release 2026.45.1 uses profile 0.5.0 / CBOR5 and preserves exact STYLE/SHX
requests, qualified face flags and separate same-named source records through
AC1032 DWG and ASCII/binary DXF production readback. Missing external resources
remain valid; broken internal STYLE roles fail structurally. MText grammar
limits are diagnosed or refused without changing a selected name.

Review uses one compact gallery and sample_AC1032. Existing unsupported sample
entities remain diagnosed; resource equality does not imply lossless geometry
or rendered equivalence. Gallery and sample review is accepted. The local
Explorer and embedded Studio now use the explicit development pair above with
Studio `3d2c1bf4` and kernel `b2656bd`. The existing examples are migrated without
expanding the catalogue. Native IFCX opening, strict validation, selected font
request inspection and physical CAD export/readback are exercised in the local
browser. Authored requests include inline MText in saved Dimension context
pictures; availability remains an application report tied to the open snapshot.
A representative catalogue text edit and anchor grip, with undo/redo, retain the
text style and update displayed text. This bounded host smoke does not certify
all annotation editing or glyph fidelity. The combined native release and matching Explorer update use their respective
package, browser/host and production-deployment checks.

## Block-attribute integration (2026.45.2)

Profile 0.6.0 / CBOR6 adds ATTDEF and ordered INSERT-owned ATTRIB, separate outer
Text and embedded MText, annotation contexts and bounded stored fields. Official
Document PR #12 merged at e7b79f16, the qualified head. Document and the host use
codec support revision 0f20af02 in the BjornFidder fork, based on canonical codec
185e8cbe. The thickness fix is not merged upstream. The host pins Studio81bbb05e,
kernel fc20d605 and compatible native model21660ce1. Frozen production changes
and smoke sources live in format-explorer/ocs-inputs. Preparation applies that
patch explicitly, aliases the former and current kernel codec URLs to the exact
same Git model, and checks the resolved dependency graph. No local path override
is used. Byte-hashed patch, source pins, lockfile and build provenance qualify
the host main/worker pair. Existing accepted sample/gallery evidence and bounded
editing/ATTSYNC checks do not imply general editor or whole-file fidelity.

## Leader and spline release

The 2026.46.0 alpha uses profile 0.8.0 / CBOR8 and adds separate Leader, MultiLeader
and Tolerance kinds. MultiLeader presentations own their branches, content,
direct block labels and saved graphics; those parts are IFCX children without
ordinary CAD entity identities. Classic Leader annotation targets remain
ordinary same-owner entities, including shared Tolerance targets. DIMLDRBLK,
MLeader styles, typed override presence and scale presentations are independent.
See [the leader contract](../leaders.md).

The release uses Document `b7f02ad6`, codec `acad0df2` and Studio `668ae67b`.
The Studio build also applies the pinned host patch for saved-picture
invalidation, scale references, headless IFCX opening and the worker protocol.
Strict production readback covers IFCX/CBOR and physical AC1032 DWG and DXF.
The grouped examples and sample_AC1032 record the specific exchange cases
exercised. Full appearance and complete CAD fidelity remain unassessed.

Owned MLeader tolerance content is preserved natively. Its physical CAD payload
is explicitly open: the provisional type3/text-context experiment proves codec
self-consistency only. Document conversion refuses that unqualified physical
interpretation. Classic Leader-to-Tolerance exchange is independently covered.
Saved graphics are captured atomically with real table bindings; unsupported
commands or referenced resources fail rather than yielding a partial picture.
Native bounds and visual evaluation of these kinds remain unavailable.


## Shared MLINE preservation candidate

The paired IFCCAD 0.10.0 and Document candidate stores one DocumentSelection V1
per capture group. Each live opaque ModelSpace MLINE points to its own root
record and a shared backing. The core validates storage integrity and ID floors
without opening the provider bytes. The Explorer inspection graph exposes the
backing edge. OCS retains blocked roots in its per-tab IFCX context. A blocked
root cannot be emitted as ordinary CAD geometry and requires a preservation-aware
save. Standalone CBOR exercises the same logical contract through the core.
The local OCS desktop and browser runs exercised IFCX edit, undo/redo,
save and reopen. Undo preserves the CAD handle allocation floor so an unrelated
linetype cannot inherit a saved IFCCAD ID. Browser WBLOCK retains the blocked
root in a whole-drawing IFCX export and allows a visible subset to be exported
as DXF. The local embedded Explorer run opened the same IFCX, reported the
blocked root and exported CBOR with strict readback.
This evidence uses the paired development dependencies.

## Explorer integration for native tables

Explorer selects official Document `a9fe25ea`, acadrust `d8ee0876` and Studio
`3f8c63bf`. The shared dependencies include native table exchange from Document
#18 and acadrust #417, the Studio table commands from #2914, and the IFCCAD
profile 0.10.0 / CBOR 10 contract. The frozen host patch carries forward IFCX
opening, attribute editing, scale and leader picture fixes. The entity catalogue
includes one compact parts-list table with a merged title and integer quantities.

## Plot-style mode and loss diagnostics

The integration candidate selects the official [Document PR #20 merge](https://github.com/HakanSeven12/opencaddocument/pull/20)
`7ef98979` with acadrust `d8ee0876`. The [physical exchange regression](../../crates/viewer/tests/document_plot_styles.rs)
checks AC1032 ASCII DXF and DWG with strict IFCX readback. Both modes, the
layout's plot-style table name and its apply flag survive. The test covers
ACI 7 as Foreground, ACI 251–255 and an independently authored True Color.
A mismatched ACI/RGB pair exports as True Color and reports the lost index
with the outgoing entity or layer handle. Named STB assignments are reported
on CAD import with their source handles. They have no native assignment field.

The two practice cases exercise drawing references. CTB retained its black
plot strokes in the selected Paper layout, with one width change from 0.265
to 0.250 mm. The Abbotsford STB excerpt retained named mode and layout
references. The installed Studio could not load its original table.
Portable plot-style assignments, table contents and output remain open under
[#16](https://github.com/OpenAEC-Foundation/ifccad/issues/16).
### External plot-style sources (profile 0.11.0 development)

The drawing's plot mode remains its CAD mode. The active Document route maps
Model and Paper layout table names to drawing-owned external CTB or STB
sources, including layouts with plot styles disabled. IFCCAD stores the
reference and any known SHA-256. DXF and DWG store the basename. The route
reports a fingerprint loss on CAD export and reports invalid or incompatible
table names on import at the affected layout.
CAD export stops when layouts bind the same external file name to different
known SHA-256 fingerprints. One file name in the CAD delivery must identify
one table.

Named assignments on ordinary entities and layers resolve through the CAD
plot-style dictionary. The output reconstructs that dictionary and preserves
ByLayer, ByBlock, explicit Normal and named selections according to their
native defaults. CTB uses the stored ACI even when an IFCCAD RGB fallback
differs. In that case the route reports the fallback change and writes the ACI.
These mappings concern stored plot intent. Testing concrete colors and line
weights also requires the exact external tables and the Studio PDF output.

## XREF integration using official nesting merges

The active release candidate selects Studio `0ca42af0` (merged PR3651),
Document `1db213a7` (merged PR32), canonical acadrust `b0b768ce` and staged native
contract `785590ab`. The profile is 0.12.0 / CBOR 12. The checked-in descriptor/frozen
lock and workflow select that pair without local source overrides or host
patches. The intentional workspace-core patch unifies the Explorer's model.

DWG/DXF/IFCCAD sources retain owner-local descriptors, typed source metadata,
locations, Attach/Overlay and original native identities. Relative nested paths
resolve from their immediate owner. The host's finite resource traversal supplies
dependent graphics and diagnostics; diamonds/repeated placements remain complete,
while only a cycle-closing edge is interrupted for the session. A direct self
reference reports Circular on its authored row. Core validation does no external IO.

Loaded external geometry remains session-only. Native and CAD root saves retain
authored references. Typed non-DWG sources still refuse CAD delivery; no automatic
source conversion or packaging is claimed. Browser bytes/reuse belong to the
selected tab and owner resource. Optional source encodings and existing placement
limits do not expand here.

The official Document pair passed its six native and two WASM configurations;
Studio's official-Document-pin candidate passed 8303 workspace tests (50 ignored),
native executable, release-WASM host/worker checks and actual desktop edit/grip/
undo/offline/cycle/palette/physical-save readback. These qualify that named
candidate, not the later Studio merge's additional upstream changes or the
release Explorer bundle. Fresh merge/processor/host/bundle checks are recorded
with the release candidate; historical browser bundles are never relabeled.

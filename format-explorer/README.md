# IFCCAD Explorer

Explorer inspects native IFCCAD and converts CAD through the same
`opencaddocument::Document` / IFCX mapping as Open CAD Studio. All drawing
processing stays in the browser. No drawing-upload API or automatic feedback
attachments exist. OCDraw remains parked.

## Inspection and preview

One validated opening owns the native snapshot. The inspector, IFCX download
and Studio preview use those same bytes. CAD input opens its original DWG/DXF
beside the generated `.ifcx`; native IFCX input opens its original bytes.
Studio internally imports IFCX into Document, so host rendering is distinct
from stored native content and core validation. Preview does not require a
DXF/DWG export. Changing CAD output format/version does not repeat CAD import.

Document structure, authored draw order, composed storage nodes, source
contributions, stored values, relationships and full-width string identities
remain available. The two curated examples are documented in
[examples](../examples/README.md). Explorer serves them as `entities.ifccad`,
`house.ifccad` with the original IFCX JSON contents. The Studio tab uses
the same example filename. Dutch/English,
pane navigation, bounded lists, search, layer filters and settings remain local
application state.

**Relationship tree** is the default view and shares the document selection
with **File tree**. The switch above both views groups drawing elements by type.
Turn it off to follow authored draw order within each owning scope and show a
layer's entities in one group. The relationship tree centers the selected object
in a scrollable graph. Incoming links sit above it and outgoing links below it.
Links retain their original field paths. The drawing's child links
use the file tree collections. Workspace links identify the active layout,
active model window and current layer. Groups start collapsed and large groups
scroll internally.
The relationship toolbar can revisit selections in the current drawing and
return to the drawing node. The chevrons beside the selected object step
through the originating layer, layout or relationship group. Layer and layout
sequences follow draw order.
The inspector shows **Properties** and **Object source** for the current
selection. Properties groups drawing ID counters, shows extrusion with its
geometry, and displays the bounds assessment separately from stored values.
The active model window, current UCS and active paper context appear with their
stored settings. References to an object are clickable.
Attribute field labels are translated in Properties, with original names
available in Object source.
**View file JSON** beside the download button opens a document preview
and labels generated or decoded IFCX. The preview shows up to the first 2 million
characters.

Selection uses explicit native-ID → CAD-handle mappings from the pinned IFCX
import, verified against that imported Document. This is **not** a physical-CAD
readback qualification. Both directions require the current generated document
and exact layout; shared block contents and unconverted entities are unmapped.
Dirty Studio original/generated tabs survive source/preview replacement. Camera
and session survive pane navigation. Restarting the viewer is an explicit action.
Cancellation and source changes invalidate late results and selection observations.

External sources remain inspectable as drawing-local resources. The entity
catalogue includes one simple DWG-XREF card and an IFC-XREF card with a two-wall
saved plan. Its existing planar-polyline card pairs ordinary native geometry with
one classic Polyline2D supplement. The house remains the second chooser entry;
advanced mixed-owner XREF/preservation fixtures stay outside the public menu.

The built-in catalogue explicitly supplies its bundled DWG and IFC to their declared
source IDs. Manual choices and nested choices keep their owning resource and source ID;
equal filenames never bind unrelated user sources. A late bundled-source response
cannot attach to a newer drawing. Authored source locations stay unchanged.

IFC placements link to the saved definition, view recipe and STEP source. The
candidate exposes IFC source identities and uses the selected tab-owned bytes for
projection/reload. A saved continuity packet alone does not populate the visible
CAD block offline; the actual IFC source must be supplied. The paired draft PRs
and final browser qualification are recorded in the coverage document.
DXF and IFCCAD drawing references still require conversion to DWG for CAD delivery;
IFC plans use their separate saved-recipe/snapshot mapping. Blocked supplements
also refuse CAD downloads. See the [coverage document](../docs/architecture/explorer-document-route.md#profile-015--cbor-15-explorer-integration).

The local candidate's explicit composite host patch includes the accepted WebGL
annotation fallback and the generic save-warning grouping. Identical diagnostics,
including those differing only by their structured owner handle, share one line
with an occurrence count. Distinct causes/values/referenced handles stay separate;
raw writer diagnostics remain complete. This local patch is tied to the recorded
OCS base and does not stand for an upstream merge or a deployment.

## Downloads and conversion boundary

IFCX/JSON keeps original native bytes, including foreign nodes and fragments.
CAD-generated IFCX keeps the exact validated generation. CBOR and CBOR + Zstd
use the core production codecs, with strict readback; they encode the validated
drawing projection. Same-encoding binary downloads retain validated source
bytes. Binary inspection and IFCX preview are labelled decoded projections,
never original IFCX fragments. Input and decompressed CBOR are capped at 64 MiB.
Compact storage remains CBOR + Zstd; Studio interchange is currently IFCX/JSON.

DXF/DWG export is optional. It uses the selected version, the shared converter,
actual CAD serialization/readback, and strict native readback of the returned
Document. Readback currently compares entity kinds/counts; it does not certify
all physical field values or complete semantic fidelity. Failure retains the
valid inspected native snapshot. No automatic version or tolerance substitution
occurs.

The migration is deliberately bounded. See the detailed
[migration coverage](../docs/architecture/explorer-document-route.md):

- Core native validation, source inspection and binary codecs remain available.
- Shared mapping diagnostics are retained verbatim; upstream losses are often
  aggregated without source locations. Reader notifications remain separate.
- Placement and derived values use the upstream finite-arithmetic mapping without
  automatic parameter quantization. Certified numerical intervals and rendered
  appearance remain **unassessed**. Old converter proofs are not borrowed.
- Adjustable/Exact tolerance, spline capture, partial recovery and
  Reject policy are unavailable. UI controls are hidden with an explanation;
  explicit API requests are rejected, never silently ignored.
- Unknown/unreported losses cannot be ruled out. The observed foundation-model
  dimension-text rendering discrepancy remains open host evidence. Counts of
  stored graphics nodes alone do not qualify correct rendering.

The archived `ifccad-convert` crate remains a reference for research and its own
regression suite. Explorer and viewer have no dependency on it. The old viewer
conversion APIs, codec helpers and route-specific tests have been retired; see
[retirement and recovery](../docs/architecture/retired-viewer-converter.md).
Native core validation, composed source inspection and binary codecs remain active.

## Development and verification

The current unpublished candidate pairs Explorer and its embedded Studio host on
IFCCAD profile 0.15.0 / CBOR 15. Published profile 0.14 qualification retains its
original pins until a separately authorized deployment. Both candidate processors
use the official Document and acadrust revisions in `ocs-source.json`. The entity catalogue includes a parts-list table with a
merged title, text cells and integer quantities. Studio includes the merged host fixes at the recorded revision.

The inspector lists authored family/CAD/Big Font/SHX names separately from
application availability. Without a supplied outcome it shows Not checked; no
font resolver or substitute is inferred. Status is tied to the open snapshot,
never stored in the native drawing. The existing catalogue is migrated without
adding font gallery panels.

Studio grip/undo picture behavior is tracked separately in OCS #2325.
Newly decoded header settings outside the shared mapping are explicitly
reported as conversion losses when they differ from defaults.

Prepare the Studio checkout at the commit in `ocs-source.json` with
`python scripts/prepare_explorer_ocs.py <studio-checkout>` before building it.
This applies the main/save/worker/plugin dependency overrides and frozen
`ocs-inputs/Cargo.lock`. The frozen host patch keeps standalone annotation
glyphs in the WebGL renderer's packed-wire fallback, including the catalogue's
Text and MText samples. Build the main and parser-worker bundles, complete the
LICENSE/supporters assets, then record/verify the bundle with the same script's
`--record-build` / `--verify-build` options. The manual Explorer workflow performs these steps explicitly.
The cache key includes dependency, lock and build configuration; changing only
attribution JSON cannot qualify old binaries. The actual asset hashes and resolved
reader identities are retained in `IFCCAD-BUILD.json`. Explorer's WASM is a separate
build. To assemble a local candidate, provide the host bundle as `OCS_ROOT` to
the development server; the build rejects stale host assets.

```text
python scripts/check_explorer_dependencies.py
wasm-pack build crates/browser --target web --out-dir ../../format-explorer/wasm-build --release -- --locked
node format-explorer/tests/wasm-smoke.mjs
npm --prefix format-explorer test
npm --prefix format-explorer run build
npm --prefix format-explorer start
```

The processor uses the repository's Rust 1.98.0 pin and wasm-pack 0.15.0. Its
command-local `RUSTFLAGS` selects `--cfg getrandom_backend="wasm_js"`, as in the Explorer workflow.
The host uses Rust 1.100.1, Trunk 0.22.1 and the wasm-bindgen version from its own
frozen lock; it is a separate build context. On Windows, resolve the worker
shell's Python command before a long build: a WindowsApps `python3` Store alias
can pass command discovery and then fail the final CSP step. Select a real Python
in that command's environment; global alias changes are unnecessary.

Pull requests into `main` and pushes to `main` run [native checks](../.github/workflows/ifccad.yml).
For processor, host and complete Explorer artifacts, manually run the
[Explorer workflow](../.github/workflows/format-explorer.yml) on a compatible
branch other than `main`. A successful compatible run on `main` deploys the site.
Upstream Studio's
`web-check.yml` only type-checks app/worker WASM; its Pages workflow publishes a
website and is not an artifact-only test route. Compare source, lock, patch,
toolchain, target, features and profile before reusing a cache or artifact. An
existing target directory alone does not establish a warm build.

The browser enables core Zstd and requires a WebAssembly-capable C compiler.
Use `PORT` for a separate loopback development port and `OCS_ROOT` for a pinned
self-hosted viewer bundle. `ocs-source.json` records Studio, Document and core
provenance; preserve Studio's license. A copied existing bundle must keep its
recorded byte hashes and explicitly record any HTML mount-path rewrite.
The workflow builds Studio independently at the pin and public URL.

Before completing Rust changes, run the repository full gate in AGENTS.md.
Frontend, WASM and packaged checks remain additional requirements. A development
server or startup smoke is not a completed migration or visual-fidelity claim.
A native release follows its own workflow.

## Optional feedback

Feedback sends only explicitly submitted category, title, description and optional
reply email to Open Feedback Studio. The form warns that accepted reports become
public GitHub issues in OpenAEC-Foundation/ifccad. Drawings, names and screenshots
are never attached automatically. Successful responses show the returned issue
link; failures retain the draft. Deploy the corresponding service mapping and
spam protection before any separately authorized production publication.

## Initial extrusion release integration

Profile 0.3.0 / CBOR 3 uses official Document merge 28f1ad1, codec 0a5542b and
compatible host core 07e1ef1. The pins require no local source patch. Inspection
shows signed thickness and owning-scope direction separately from widths and
lineweight. Paper uses its separate numeric domain. The seven existing catalogue
objects have thickness 15 mm and base Z=0. The separate gallery is not shipped.
That initial host lacked the Circle/Arc display fix from OCS #2361; the current
upstream set below supersedes its application pins.

The host kernel pin 3a77b22 aligns its codec with Document. Compared with
faf2ee7, it also includes the upstream periodic-rim seam fix in B-rep meshing;
this dependency adoption does not claim additional native CAD coverage.

## Historical upstream rendering integration

OCS source 3d2c1bf4 contains 4a637fdbe, the fix for circle/arc thickness
wires staying on the regular wire path instead of the base-only analytical GPU
path (OCS #2361). Document 3a3676b, codec ef27529c and kernel b2656bd are pinned
together; the native 2026.45.0 release remains unchanged. The kernel also adds
a bounded finest meshing retry and centerline selection/span corrections.



### Combined 2026.45.1 integration

The combined release includes the annotation contexts and uses
profile 0.5.0 / CBOR5 through the exact pins above. Its separately built host,
parser worker and browser reader use one compatible native/Document/codec set.
The preparation script respects Cargo's resolved target directory when locating
the parser-worker artifact. Its build record includes source/config/lock identity
and asset hashes. The existing catalogue and house examples retain their scope.

The bounded local smoke exercises actual IFCX opening, request inspection,
CAD export/readback, and catalogue text edit/grip with undo/redo. Saved context
MText requests are included in the inspector inventory. Native validation and
source preservation do not certify complete host glyph or annotation editing
fidelity. The2026.45.1 Explorer update is delivered through the checked production workflow.

## Web timer continuity

The earlier Explorer bundle pinned `wasmtimer` 0.4.3 and `pin-utils`: its 0.4.5
standalone probe stopped both short intervals without a drawing or renderer.
That historical result does not qualify a changed application context.

The current stock host lock selects 0.4.5. Studio includes the `2c61a41c` fix that explicitly routes its
web subscriptions through independent browser `setInterval` streams in
`src/app/view/mod.rs`, bypassing the shared wasmtimer driver for the control poll,
embed bridge and drop-open path (upstream #1775/#3882). The native subscription
path remains separate. Current browser qualification must demonstrate sustained
control/open/save behavior; this is not a claim that the 0.4.5 library bug itself
was repaired.

The bundle record includes `frozenLockSha256`. Assembly checks it against the
selected lock, pins and asset hashes; changing attribution cannot qualify old
binaries. The exact current pairing and remaining qualification are described in
the [coverage document](../docs/architecture/explorer-document-route.md).

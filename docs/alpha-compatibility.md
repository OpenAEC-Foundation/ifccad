# IFCCAD alpha compatibility policy

Agreed on 26 October 2026. Extended in December 2026: files stay readable from
profile 0.15.0.

Applications use IFCCAD as the file people work in, so a file has to open in every
later release.

## Files stay readable from profile 0.15.0

A release reads files of every published profile from 0.15.0 and every CBOR
mapping from revision 15, plain or with Zstd, and writes only the newest one.
Opening and saving a file is the whole migration.

A new profile therefore only adds to the one before it: new kinds, new optional
fields, new values. A change that would alter the meaning of an existing file or
reject it needs a reader that translates the old form, in the same change. The
reader keeps the schema module of each supported profile, and
`tests/ifccad_earlier_profiles.rs` opens a stored file of each one.

## What is not covered

IFCCAD remains an alpha drawing profile. Its semantics, APIs and encodings can
still change. Files of profiles before 0.15.0 need the release that wrote them,
and an older release does not open a file of a newer profile. Public documentation
and release notes must state this clearly. The policy covers the IFCCAD JSON/IFCX
profile and its CBOR and CBOR + Zstd representations, not IFCX generally.

## Releases and development drafts

Published release artifacts and tags remain fixed, so their behavior and format
contracts can be identified and reproduced. Release notes must identify known
breaking changes and the profile/encoding versions supported by that release.

The first native source alpha, 2026.44.0, publishes profile 0.1.0, CBOR mapping
revision 1 and optional Zstd transport revision 1. Its tagged snapshot is fixed.
Native alpha 2026.44.1 advances to profile 0.2.0 and CBOR mapping revision 2;
Zstd transport stays at revision 1 with inner mapping 2. The active reader does
not retain the 2026.44.0 profile/CBOR reader or promise migration.
Native alpha 2026.45.0 publishes profile 0.3.0 / CBOR3. The annotation
development candidate uses unpublished profile 0.4.0 / CBOR4, with Zstd transport
1 unchanged; select its exact source revision rather than its unchanged package
version. It does not replace the fixed 2026.45.0 release contract.
The [release and file-version policy](releases.md) defines subsequent increments;
several unpublished edits can share a next draft identifier. A software version
is not a statement of file compatibility.

Reassess this policy as coverage and the format contract mature. A wider or
narrower commitment requires an explicit new decision and documented scope.

# Candidate IFCCAD conformance

The [IFCCAD candidate](ifccad/README.md) exercises the provisional JSON/IFCX
profile through strict production native reading. The [base-CBOR candidate](ifccad-cbor/README.md)
qualifies its separate mapping revision and production reader. [Optional native
Zstd transport](ifccad-cbor-zstd/README.md) retains the same inner CBOR contract.
Profile 0.13.0 and CBOR revision 13 extend XREF transforms and allow Paper/local-block owners.
They also share external-source identities and locators between drawings, SHX/font
files, CTB/STB and table files; consumer roles remain independently typed.
Its IFCX and CBOR files are independently authored by `splines.py`.

The unpublished OCDraw candidate and its case index are parked under
`legacy/ocdraw/conformance/next/ocdraw` at the repository root. They are outside
ordinary test discovery. Restore their complete frozen checkpoint for legacy work;
see [parking](../../docs/ocdraw-parking.md).

Numbered released collections remain immutable historical material. Their package
readers and schemas remain available from Git history and do not become requirements
of the active IFCCAD reader. No supported release is published by this migration.

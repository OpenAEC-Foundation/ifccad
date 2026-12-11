# OCS IFC-XREF comparison fixture

`ocs-saved-v3-packet.json` contains the exact UTF-8 comparison packet from
the synthetic `tests/fixtures/ifc-xref/saved-v3-xref.dxf` in OpenCADStudio
revision `8057263d23217a066d8d6563753eb752fd2dd5ec` (PR #4697). It is the
concatenation of the payload chunks in the `OPENAEC_IFC_XREF_CONTINUITY`
dictionary record for token `013dd6e09d5d7cf66db54db8e53c4820`.

- DXF SHA-256 `c2632d7ed383f8ba22f4caf46eee9b66c457236b8d51d172f17bb9daf19c72ca`
- Packet SHA-256 `d2d3c6b8298b7a111dc9d035901390c5f265b47990e7a224fc3cbdec73eef839`

The fixture has eight source line handles and uses accepted projection
generation 3. Preserve the bytes when modifying the test.

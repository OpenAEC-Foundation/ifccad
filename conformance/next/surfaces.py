"""Independently author mesh, image and IFCX content fixtures for revision 16."""
import copy
import json
from pathlib import Path

from literal_cbor import decode, encode

root = Path(__file__).resolve().parent
ifcx_root = root / "ifccad"
cbor_root = root / "ifccad-cbor"
fixture = json.loads(
    (root.parents[1] / "tests/fixtures/ifccad/hello-cad.ifcx").read_text(encoding="utf-8")
)
literal = decode((cbor_root / "valid/line-signed-zero.ifccad.cbor").read_bytes())
assert literal[1] == 16


def write_json(path, value):
    path.write_bytes((json.dumps(value, indent=2, ensure_ascii=False) + "\n").encode("utf-8"))


def index(path, entry):
    value = json.loads(path.read_text(encoding="utf-8"))
    cases = value if isinstance(value, list) else value["cases"]
    if all(case["file"] != entry["file"] for case in cases):
        cases.append(entry)
    write_json(path, value)


def ifcx(name, change, error=None):
    document = copy.deepcopy(fixture)
    change(document, {node["path"]: node for node in document["data"]})
    file = f"{'invalid' if error else 'valid'}/{name}.ifcx"
    write_json(ifcx_root / file, document)
    entry = {"file": file, "valid": error is None}
    if error:
        entry["reportContains"] = error
    index(ifcx_root / "cases.json", entry)


def cbor(name, change, error=None):
    document = copy.deepcopy(literal)
    change(document[2])
    file = f"{'invalid' if error else 'valid'}/{name}.ifccad.cbor"
    (cbor_root / file).write_bytes(encode(document))
    (cbor_root / f"{file}.diag").write_text(
        f"Literal {name} record, authored without the production writer.\n{document!r}\n",
        encoding="utf-8",
    )
    entry = {"file": file, "valid": error is None, "diagnostic": f"{file}.diag"}
    if error:
        entry["errorClass"] = error
    index(cbor_root / "cases.json", entry)


VERTICES = [[0.0, 0.0, 0.0], [4.0, 0.0, 1.0], [4.0, 3.0, -0.0], [0.0, 3.0, 2.0], [2.0, 1.5, 5.0]]
MESH = {
    "vertices": VERTICES,
    "faces": [[0, 1, 2, 3], [0, 1, 4]],
    "subdivisionLevel": 2,
    "creases": [{"edge": [0, 1]}, {"edge": [1, 2], "sharpness": 1.5}],
}
IMAGE = {
    "source": "/cad/d1/externalSource/1",
    "origin": [155000.0, 463000.0, 0.0],
    "pixelX": [0.25, 0.0, 0.0],
    "pixelY": [0.0, 0.25, 0.0],
    "size": [2000.0, 1000.0],
    "clip": {"outline": {"type": "rectangle", "corners": [[-0.5, -0.5], [999.5, 499.5]]}},
    "fade": 40,
    "transparent": True,
}


def drawable(nodes, attribute, value):
    attributes = nodes["/cad/d1/e1"]["attributes"]
    del attributes["ifccad::geom::lineSegment"]
    attributes[attribute] = value


def mesh(**changes):
    return lambda _, nodes: drawable(nodes, "ifccad::geom::mesh", {**MESH, **changes})


def image(**changes):
    def change(document, nodes):
        drawable(nodes, "ifccad::image", {**IMAGE, **changes})
        drawing = nodes["/cad/d1"]
        drawing["children"]["externalSource1"] = IMAGE["source"]
        drawing["attributes"]["ifccad::drawing"]["nextExternalSourceId"] = 2
        document["data"].append({
            "path": IMAGE["source"],
            "attributes": {"ifccad::externalSource": {
                "name": "aerial",
                "location": {"kind": "uriReference", "uri": "aerial/2026.png"},
                "source": {"format": "image"},
            }},
        })

    return change


def content(document, nodes):
    document["header"]["exampleSchema"] = "2026.52.0"
    document["imports"].append({"uri": "https://example.org/roads.ifcx", "integrity": "sha256-AA"})
    document["schemas"]["example::road::width"] = {"value": {"dataType": "Real"}}
    nodes["/cad/d1/e1"]["attributes"]["example::road::width"] = 3.5
    nodes["/cad/d1"]["children"]["roads"] = "/roads"
    document["data"] += [
        {"path": "/roads", "children": {"main": "/roads/main", "removed": None}},
        {"path": "/road-type", "attributes": {"example::road::surface": {"layers": [1, 2.0, None]}}},
        {
            "path": "/roads/main",
            "children": {"axis": "/cad/d1/e1"},
            "inherits": {"type": "/road-type"},
            "attributes": {"example::road::name": "Hoofdweg", "example::road::closed": None},
        },
    ]


ifcx("mesh", mesh())
ifcx("mesh-missing-vertex", mesh(faces=[[0, 1, 5]]), "IFCCAD-MESH-001")
ifcx("mesh-short-face", mesh(faces=[[0, 1]]), "IFCCAD-MESH-001")
ifcx("mesh-negative-sharpness", mesh(creases=[{"edge": [0, 1], "sharpness": -1.0}]), "IFCCAD-MESH-001")
ifcx("image", image())
ifcx("image-percentage", image(contrast=101), "IFCCAD-IMAGE-001")
ifcx("image-missing-source", image(source="/cad/d1/externalSource/2"), "IFCCAD-IMAGE-001")
ifcx("ifcx-content", content)

MESH_BODY = {0: VERTICES, 1: MESH["faces"], 2: 2, 3: [{0: [0, 1]}, {0: [1, 2], 1: 1.5}]}
IMAGE_BODY = {
    0: 1, 1: IMAGE["origin"], 2: IMAGE["pixelX"], 3: IMAGE["pixelY"], 4: IMAGE["size"],
    5: {0: {0: 0, 1: {0: IMAGE["clip"]["outline"]["corners"]}}}, 8: 40, 11: True,
}


def kind(code, body):
    def change(document):
        entity = document[5][5][0][1]
        entity[2], entity[3] = code, {0: body}
        if code == 24:
            document[2][17] = 2
            document[29] = [{0: 1, 1: "aerial", 2: {0: 0, 1: {0: "aerial/2026.png"}}, 3: {0: 9, 1: {}}}]

    return change


def text(value):
    return lambda document: document.__setitem__(33, value)


CONTENT = json.dumps({
    "header": {"exampleSchema": "2026.52.0"},
    "nodes": {"/cad/d1/e1": {"attributes": {"example::road::width": 3.5}}, "/roads": {}},
})

cbor("mesh", kind(23, MESH_BODY))
cbor("mesh-missing-vertex", kind(23, {**MESH_BODY, 1: [[0, 1, 5]]}), "InvalidDocument")
cbor("mesh-unknown-field", kind(23, {**MESH_BODY, 4: 0}), "Malformed")
cbor("image", kind(24, IMAGE_BODY))
cbor("image-null-clip", kind(24, {**IMAGE_BODY, 5: None}), "Malformed")
cbor("ifcx-content", text(CONTENT))
cbor("ifcx-content-duplicate-member", text('{"nodes":{"/a":{},"/a":{}}}'), "Malformed")
cbor("ifcx-content-cad-attribute",
     text('{"nodes":{"/cad/d1/e1":{"attributes":{"ifccad::entity":{}}}}}'), "InvalidDocument")

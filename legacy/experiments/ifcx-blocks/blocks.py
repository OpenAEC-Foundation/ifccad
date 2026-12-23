"""Opt-in IFCX graph experiment on canonical IFCCAD 0.15 JSON snapshots."""

import argparse
import copy
import json
import math
from pathlib import Path
import re
import subprocess
import tempfile

PROFILE = {"uri": "urn:example:ifccad:0.15.0"}
USD = {"uri": "https://ifcx.dev/@openusd.org/usd@v1.ifcx"}
USD_OP = "usd::xformop"
EX = "ifccad::experiment::"
INSERT, FACTORS, PROTOTYPE = EX + "insert", EX + "factors", EX + "prototype"
BLOCK = "ifccad::blockDefinition"
INSTANCE = "ifccad::blockInstance"
ANNOTATION = "ifccad::annotation"
PLACEMENT = "ifccad::geom::placement"
PRIMITIVES = {"ifccad::geom::" + kind for kind in
              ("point", "circle", "arc", "ellipse", "ellipseArc", "planarPolyline")}
SCHEMAS = {
    INSERT: {"value": {"dataType": "Boolean"}},
    PROTOTYPE: {"value": {"dataType": "Reference"}},
    FACTORS: {"value": {"dataType": "Object", "objectRestrictions": {"values": {
        "rotation": {"dataType": "Real", "optional": True},
        **{axis: {"dataType": "Array", "arrayRestrictions": {
            "value": {"dataType": "Real"}, "min": 3, "max": 3},
            "optional": axis == "scale"} for axis in ("xAxis", "yAxis", "scale")},
    }}}},
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"Duplicate key {key}")
        result[key] = value
    return result


def read(path):
    return json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique)


def index(file):
    return unique((n["path"], n) for n in file["data"])


def verify_native(viewer, path):
    proc = subprocess.run([str(viewer.resolve()), "drawing", str(path.resolve())],
                          capture_output=True, timeout=30, check=True)
    results = [v["result"] for line in proc.stdout.splitlines()
               if (v := json.loads(line)).get("type") == "result"]
    result, = results
    validation = result["validation"]
    require(result["failure"] is None and validation["strictAvailable"]
            and validation["status"] == "valid", f"{path}: {validation}")


def alias(path):
    require(re.fullmatch(r"/cad/d[0-9]+(?:/[a-zA-Z0-9]+)*", path), f"Unknown path {path}")
    return path[5:].replace("/", "_")


def native_path(name):
    path = "/cad/" + name.replace("_", "/")
    require(alias(path) == name, f"Invalid alias {name}")
    return path


def cross(x, y):
    return [x[1]*y[2] - x[2]*y[1], x[2]*y[0] - x[0]*y[2], x[0]*y[1] - x[1]*y[0]]


def matrix(frame, rotation=0, scale=(1, 1, 1)):
    """Row vectors. Base subtraction belongs to the inherited content node."""
    x, y = frame["xAxis"], frame["yAxis"]
    for row in (x, y, frame["origin"], scale):
        require(len(row) == 3 and all(type(v) in (float, int) for v in row), "Expected XYZ")
    z = cross(x, y)
    c, s = math.cos(rotation), math.sin(rotation)
    if rotation == 0 and list(scale) == [1, 1, 1]:
        rows = [x, y, z]
    else:
        rows = [[(c*a + s*b)*scale[0] for a, b in zip(x, y)],
                [(-s*a + c*b)*scale[1] for a, b in zip(x, y)],
                [a*scale[2] for a in z]]
    result = [row + [0] for row in rows] + [frame["origin"] + [1]]
    require(all(math.isfinite(v) for row in result for v in row), "Nonfinite matrix")
    return {"transform": result}


# CAD reference fields exercised by the selected drawings, including field
# object references. Never relabel arbitrary strings such as tag or text content.
REFERENCE_KEYS = {
    "layer", "style", "scaleId", "source", "definition", "linePattern", "dimensionStyle",
    "annotationEntity", "modelWindows", "activeLayout", "currentLayer", "activeModelWindow",
    "currentScale", "textStyle", "symbolSource", "view", "ifcDefinition", "model",
}


def references(value, names, key="", parent=""):
    if isinstance(value, list):
        return [references(item, names, key, parent) for item in value]
    if isinstance(value, dict):
        return {k: references(v, names, k, value.get("kind", key)) for k, v in value.items()}
    if isinstance(value, str) and (key in REFERENCE_KEYS or
            (key == "value" and parent in ("Object", "linePattern")) or
            (key == "path" and parent == "target")):
        return names.get(value, value)
    return value


def make_prototype(name, children, attrs):
    proto = "prototype_" + name
    attrs[PROTOTYPE] = proto
    base = attrs[BLOCK]["basePoint"]
    if not any(base):
        return [{"path": proto, "children": children}]
    # Keep p - base separate from the occurrence's translation even for large bases.
    content = "content_" + name
    offset = {"origin": [-v for v in base], "xAxis": [1, 0, 0], "yAxis": [0, 1, 0]}
    return [{"path": proto, "children": {"content": content}},
            {"path": content, "children": children, "attributes": {USD_OP: matrix(offset)}}]


def make_body(name, attrs, children, prototypes):
    insert = attrs.pop(INSTANCE)
    require(set(insert) == {"definition", "transform"}, "Unexpected INSERT fields")
    t = insert["transform"]
    frame = t["placement"]
    factors = {k: v for k, v in t.items() if k != "placement"}
    op = matrix(frame, **factors)
    # The matrix carries translation. Retain the authored split only where necessary.
    payload = {USD_OP: op}
    if factors:
        payload[FACTORS] = {**factors, "xAxis": frame["xAxis"], "yAxis": frame["yAxis"]}
    if ANNOTATION in attrs:
        payload[ANNOTATION] = attrs.pop(ANNOTATION)
    require("body" not in children, "Reserved body key")
    children["body"] = "body_" + name
    attrs[INSERT] = True
    return {"path": children["body"], "inherits": {"block": prototypes[insert["definition"]]},
            "attributes": payload}


def project(native, primitives=False):
    """Expand only stored INSERT relationships. Reject ambiguous source graphs."""
    file = copy.deepcopy(native)
    require(file["imports"] == [PROFILE] and file["schemas"] == {}, "Expected 0.15 snapshot")
    nodes = index(file)
    names = {path: alias(path) for path in nodes}
    definitions = {p: "prototype_" + alias(p) for p, n in nodes.items() if BLOCK in n["attributes"]}
    targets = {a[INSTANCE]["definition"] for n in nodes.values() if INSTANCE in (a := n["attributes"])}
    require(definitions and targets == definitions.keys(), "Requires referenced definitions only")
    file["imports"].append(USD)
    file["schemas"] = copy.deepcopy(SCHEMAS)
    file["data"] = []
    for path, node in nodes.items():
        name = alias(path)
        require(not (node.keys() - {"path", "attributes", "children"}), f"Non-snapshot {name}")
        attrs = node["attributes"]
        require(not any(k.startswith((EX, "usd::")) for k in attrs), f"Conflicting role on {name}")
        children = {k: alias(v) for k, v in node.get("children", {}).items()}
        extra = []
        if BLOCK in attrs:
            extra = make_prototype(name, children, attrs)
            children = {}
        elif INSTANCE in attrs:
            extra = [make_body(name, attrs, children, definitions)]
        elif (primitives and PLACEMENT in attrs and "ifccad::entity" in attrs
              and PRIMITIVES.intersection(attrs) and not children):
            attrs[USD_OP] = matrix(attrs.pop(PLACEMENT))
        out = {"path": name}
        if children:
            out["children"] = children
        out["attributes"] = references(attrs, names)
        for item in extra:
            if "attributes" in item:
                item["attributes"] = references(item["attributes"], names)
        file["data"].extend([out, *extra])
    index(file)
    return file


def unpack(op, factors):
    factors = factors or {}
    rows = op["transform"]
    placement = {"origin": rows[3][:3], "xAxis": rows[0][:3], "yAxis": rows[1][:3]}
    if factors:
        placement.update({k: factors[k] for k in ("xAxis", "yAxis")})
    return {"placement": placement, **{k: factors[k] for k in ("rotation", "scale") if k in factors}}


def restore(graph):
    """Decode only this experiment's canonical output. Never guess a CAD factorization."""
    file = copy.deepcopy(graph)
    nodes = index(file)
    names = {p: native_path(p) for p in nodes if p.startswith("d")}
    definitions = {n["attributes"][PROTOTYPE]: native_path(p) for p, n in nodes.items()
                   if BLOCK in n.get("attributes", {})}
    file.update(imports=[PROFILE], schemas={}, data=[])
    primitives = False
    for name, node in nodes.items():
        if name.startswith(("body_", "prototype_", "content_")):
            continue
        attrs = node["attributes"]
        children = node.get("children", {})
        if BLOCK in attrs:
            children = nodes[attrs.pop(PROTOTYPE)]["children"]
            if "content" in children:
                children = nodes[children["content"]]["children"]
        elif INSERT in attrs:
            del attrs[INSERT]
            body = nodes[children.pop("body")]
            values = body["attributes"]
            attrs[INSTANCE] = {"definition": definitions[body["inherits"]["block"]],
                               "transform": unpack(values[USD_OP], values.get(FACTORS))}
            if ANNOTATION in values:
                attrs[ANNOTATION] = values[ANNOTATION]
        elif USD_OP in attrs:
            primitives = True
            attrs[PLACEMENT] = unpack(attrs.pop(USD_OP), None)["placement"]
        out = {"path": native_path(name), "attributes": references(attrs, names)}
        if children:
            out["children"] = {k: native_path(v) for k, v in children.items()}
        file["data"].append(out)

    # Compare every auxiliary node and matrix independently of data array order.
    def canonical(snapshot):
        return json.dumps({**snapshot, "data": index(snapshot)}, sort_keys=True, allow_nan=False)

    require(canonical(project(file, primitives)) == canonical(graph),
            "Inconsistent or unsupported graph")
    return file


def normalized(file):
    """The two native fixture writers differ on absent vs empty child maps."""
    result = copy.deepcopy(file)
    for node in result["data"]:
        if node.get("children") == {}:
            del node["children"]
    return result


def write(path, file):
    text = json.dumps(file, ensure_ascii=False, indent=2, allow_nan=False)
    # Keep vector coordinates and rows of each matrix together.
    text = re.sub(r"\[\n *-?[0-9][0-9.eE+-]*(?:,\n *-?[0-9][0-9.eE+-]*){1,3}\n *\]",
                  lambda m: json.dumps(json.loads(m[0])), text)
    with path.open("x", encoding="utf-8", newline="\n") as out:
        out.write(text + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["project", "restore"])
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--viewer", type=Path, required=True, help="Native viewer CLI for 0.15")
    parser.add_argument("--primitives", action="store_true", help="Also project six primitive families")
    args = parser.parse_args()
    file = read(args.source)
    if args.action == "project":
        verify_native(args.viewer, args.source)
        result = project(file, args.primitives)
        require(restore(result) == normalized(file), "Native fields changed")
        write(args.destination, result)
    else:
        require(not args.primitives, "restore detects primitive matrices")
        result = restore(file)
        with tempfile.TemporaryDirectory() as tmp:
            candidate = Path(tmp) / "restored.ifcx"
            write(candidate, result)
            verify_native(args.viewer, candidate)
        write(args.destination, result)


if __name__ == "__main__":
    main()

"""Variant B: inherit Body + Attributes and place the occurrence as a whole."""

import argparse
import copy
import math
from pathlib import Path
import tempfile

import blocks as b

ATTR = "ifccad::blockAttribute"
DEF = "ifccad::attributeDefinition"
SLOT, ID, ORDER, MTEXT = (b.EX + k for k in ("template", "attributeId", "order", "embedded"))
LOCAL_SCHEMAS = {key: {"value": {"dataType": kind}} for key, kind in
                 [(SLOT, "Reference"), (ID, "String"), (ORDER, "Integer"), (MTEXT, "Object")]}
OP = b.USD_OP


def dot(a, v):
    return math.fsum(x*y for x, y in zip(a, v, strict=True))


def rows(op):
    m = op["transform"]
    b.require(len(m) == 4 and all(len(r) == 4 for r in m)
              and [r[3] for r in m] == [0, 0, 0, 1]
              and all(type(x) in (float, int) and math.isfinite(x) for r in m for x in r),
              "Expected a finite affine row-vector matrix")
    return [r[:3] for r in m]


def relative(frame, parent):
    """Solve L * parent = frame. Subtract origins before applying the inverse."""
    x, y, z, p = rows(parent)
    cofactors = [b.cross(y, z), b.cross(z, x), b.cross(x, y)]
    det = dot(x, cofactors[0])
    b.require(math.isfinite(det) and det != 0, "Singular occurrence")
    axes = rows(b.matrix(frame))
    axes[3] = [a-v for a, v in zip(axes[3], p)]
    return {"transform": [[dot(a, col)/det for col in cofactors] + [int(i == 3)]
                          for i, a in enumerate(axes)]}


def placed(local, parent):
    """Reconstruct a representable Text frame. Never average scales or erase shear."""
    x, y, z, p = rows(parent)
    axes = [[dot(a, col) for col in zip(x, y, z)] for a in rows(local)]
    u, v, w, offset = axes
    b.require(max(abs(dot(u, u)-1), abs(dot(v, v)-1), abs(dot(u, v)),
                  math.dist(b.cross(u, v), w)) < 1e-12,
              "Edited local transform cannot be expressed as a native text frame")
    return {"origin": [a+t for a, t in zip(offset, p)], "xAxis": u, "yAxis": v}


def prototype(nodes, proto, slots):
    """ATTDEF stays in draw order. Only its ID is used to address a value slot."""
    src = nodes[proto]
    body = src["children"].get("content")
    if body is None:
        body = "geometry_" + proto
        nodes[body] = {"path": body, "children": src["children"]}
    group = "values_" + proto
    src["children"] = {"Body": body, "Attributes": group}
    targets = {}
    for key in nodes[body]["children"].values():
        attdef = nodes[key]["attributes"].get(DEF)
        if attdef and not attdef["flags"].get("constant"):
            targets[key] = "slot_" + key
            nodes[targets[key]] = {"path": targets[key], "attributes": {SLOT: key}}
    nodes[group] = {"path": group, "children": targets}
    slots[proto] = targets


def project(native):
    graph = b.project(native, primitives=True)
    graph["schemas"].update(copy.deepcopy(LOCAL_SCHEMAS))
    nodes = b.index(graph)
    slots = {}
    inserts = []
    for name, n in list(nodes.items()):
        attrs = n.get("attributes", {})
        if b.BLOCK in attrs:
            prototype(nodes, attrs[b.PROTOTYPE], slots)
        if b.INSERT in attrs:
            inserts.append(name)
    for name in inserts:
        node = nodes[name]
        children = node.pop("children")
        body = nodes.pop(children.pop("body"))
        node["inherits"] = body["inherits"]
        node["attributes"].update(body["attributes"])
        parent = node["attributes"][OP]
        available = set(slots[node["inherits"]["block"]])
        prefix = name + "/Attributes"
        extras = {}
        for order in range(len(children)):
            source = children[str(order)]
            value = nodes.pop(source)
            attrs = value["attributes"]
            payload = attrs[ATTR]
            link = payload.get("definition")
            if link in available:
                available.remove(link)
                path = prefix + "/" + link
                del payload["definition"]  # conveyed by the inherited slot
            else:
                # Missing, duplicate or constant bindings cannot be guessed from tags.
                path = source
                extras["extra_" + source] = path
            value["path"] = path
            attrs[ID], attrs[ORDER] = source, order
            outer = attrs.pop(b.PLACEMENT)
            attrs[OP] = relative(outer, parent)
            if "mText" in payload:
                embedded = payload.pop("mText")
                child = "embedded_" + source
                value["children"] = {"MText": child}
                op = relative(embedded.pop("placement"), b.matrix(outer))
                nodes[child] = {"path": child, "attributes": {OP: op, MTEXT: embedded}}
            nodes[path] = value
        if extras:
            nodes[prefix] = {"path": prefix, "children": extras}
    graph["data"] = list(nodes.values())
    return graph


def equivalent(x, y, path=""):
    """Permit roundoff in recomposed coordinates only, never in IDs or booleans."""
    if isinstance(x, dict) and isinstance(y, dict):
        b.require(x.keys() == y.keys(), f"Different keys at {path}: {x.keys() ^ y.keys()}")
        for key in x:
            equivalent(x[key], y[key], f"{path}/{key}")
    elif isinstance(x, list) and isinstance(y, list):
        b.require(len(x) == len(y), f"Different lengths at {path}")
        for a, v in zip(x, y):
            equivalent(a, v, path)
    elif type(x) in (int, float) and type(y) in (int, float) and (
            path.endswith(("/transform", "/origin", "/xAxis", "/yAxis"))):
        b.require(abs(x-y) <= 1e-10, f"Frame mismatch at {path}: {x} vs {y}")
    else:
        b.require(type(x) is type(y) and x == y, f"Mismatch at {path}: {x} vs {y}")


def snapshot(file):
    return {**file, "data": b.index(b.normalized(file))}


def restore(graph):
    file = copy.deepcopy(graph)
    for key in LOCAL_SCHEMAS:
        del file["schemas"][key]
    nodes = b.index(file)
    inserts = {}
    for name, n in list(nodes.items()):
        attrs = n.get("attributes", {})
        if b.BLOCK in attrs:
            proto = nodes[attrs[b.PROTOTYPE]]
            body, group = (proto["children"][k] for k in ("Body", "Attributes"))
            for key in nodes.pop(group)["children"].values():
                del nodes[key]
            if body.startswith("geometry_"):
                proto["children"] = nodes.pop(body)["children"]
            else:
                proto["children"] = {"content": body}
        if b.INSERT in attrs:
            inserts[name] = n

    values = {name: {} for name in inserts}
    owners = {}
    for name in inserts:
        for extra in nodes.pop(name + "/Attributes", {}).get("children", {}).values():
            b.require(extra not in owners, "Multiple attribute owners")
            owners[extra] = name
    # Order is explicitly stored. The IFCX data array is not an ownership list.
    for path, n in list(nodes.items()):
        attrs = n.get("attributes", {})
        if ATTR not in attrs:
            continue
        del nodes[path]
        source, order = attrs.pop(ID), attrs.pop(ORDER)
        if path in owners:
            owner = owners[path]
        else:
            owner, key = path.split("/Attributes/")
            attrs[ATTR]["definition"] = key
        parent = inserts[owner]["attributes"][OP]
        outer = placed(attrs.pop(OP), parent)
        attrs[b.PLACEMENT] = outer
        if "children" in n:
            child = nodes.pop(n.pop("children")["MText"])["attributes"]
            attrs[ATTR]["mText"] = {**child[MTEXT],
                                    "placement": placed(child[OP], b.matrix(outer))}
        b.require(source not in nodes and str(order) not in values[owner], "Duplicate attribute")
        n["path"] = source
        nodes[source] = n
        values[owner][str(order)] = source
    for name, n in inserts.items():
        dest = "body_" + name
        attrs = n["attributes"]
        body_attrs = {k: attrs.pop(k) for k in (OP, b.FACTORS, b.ANNOTATION) if k in attrs}
        nodes[dest] = {"path": dest, "inherits": n.pop("inherits"), "attributes": body_attrs}
        n["children"] = {**values[name], "body": dest}
    file["data"] = list(nodes.values())
    native = b.restore(file)
    equivalent(snapshot(graph), snapshot(project(native)))
    return native


def main(project=project, restore=restore, description=__doc__):
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("action", choices=["project", "restore"])
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--viewer", type=Path, required=True)
    args = parser.parse_args()
    file = b.read(args.source)
    if args.action == "project":
        b.verify_native(args.viewer, args.source)
        result = project(file)
        equivalent(snapshot(file), snapshot(restore(result)))
    else:
        result = restore(file)
        with tempfile.TemporaryDirectory() as tmp:
            candidate = Path(tmp) / "restored.ifcx"
            b.write(candidate, result)
            b.verify_native(args.viewer, candidate)
    b.write(args.destination, result)


if __name__ == "__main__":
    main()

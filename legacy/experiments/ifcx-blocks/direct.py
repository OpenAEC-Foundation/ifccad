"""Variant C: address ATTDEFs directly on Body. Normalize through variant B."""

import copy

import blocks as b
import instance as inst

OP = b.USD_OP
INDEX = b.EX + "drawIndex"
INDEX_SCHEMA = {"value": {"dataType": "Integer"}}
XREF = "ifccad::xref"
LEADER = "ifccad::leaderGraphics"
LABEL = "ifccad::multiLeaderText"
CLIP = "ifccad::instanceClip"


def frame_op(record, key, attrs, reverse):
    """Move one rigid frame between its native field and the owning node."""
    if reverse:
        record[key] = b.unpack(attrs.pop(OP), None)["placement"]
    else:
        b.require(OP not in attrs, "Conflicting scene transforms")
        attrs[OP] = b.matrix(record.pop(key))


def transform_op(record, attrs, reverse):
    """XREF or alternate INSERT presentation, including its authored split."""
    if reverse:
        record["transform"] = b.unpack(attrs.pop(OP), attrs.pop(b.FACTORS, None))
    else:
        transform = record.pop("transform")
        frame = transform.pop("placement")
        b.require(OP not in attrs, "Conflicting scene transforms")
        attrs[OP] = b.matrix(frame, **transform)
        if transform:
            attrs[b.FACTORS] = {**transform, "xAxis": frame["xAxis"], "yAxis": frame["yAxis"]}


def convert_frames(nodes, reverse):
    for name, node in list(nodes.items()):
        a = node.get("attributes", {})
        # Alternate representations and clip planes are scoped data. Applying
        # their matrices to the primary scene would move the entire INSERT.
        for context in a.get(b.ANNOTATION, {}).get("contexts", []):
            view = context.get("presentation", {})
            if (reverse and OP in view) or (not reverse and "placement" in view.get("transform", {})):
                transform_op(view, view, reverse)
        presentation = a.get("ifccad::multiLeader", {}).get("presentation", {})
        if ("plane" in presentation and not reverse) or (reverse and OP in presentation):
            frame_op(presentation, "plane", presentation, reverse)
        plane = a.get(CLIP, {}).get("placement", {})
        if plane.get("type") == "rigid":
            frame_op(plane, "placement", plane, reverse)
        if XREF in a:
            transform_op(a[XREF], a, reverse)
        elif LEADER in a:
            frame_op(a[LEADER], "placement", a, reverse)
        elif LABEL in a:
            frame_op(a[LABEL]["text"], "placement", a, reverse)
        elif reverse:
            # Variant B already uses USD on ordinary leaf primitives, on
            # INSERTs, values, their MText and nonzero base translations.
            primitive = (b.PRIMITIVES.intersection(a) and "ifccad::entity" in a
                         and not node.get("children"))
            if OP in a and not primitive and not name.startswith("content_") and not (
                    inst.MTEXT in a or b.INSERT in a or inst.ATTR in a):
                frame_op(a, b.PLACEMENT, a, True)
        elif b.PLACEMENT in a:
            frame_op(a, b.PLACEMENT, a, False)

        if inst.DEF not in a:
            continue
        definition = a[inst.DEF]
        if reverse and "MText" in node.get("children", {}):
            child = nodes.pop(node["children"].pop("MText"))["attributes"]
            if not node["children"]:
                del node["children"]
            definition["mText"] = {**child[inst.MTEXT],
                                   "placement": inst.placed(child[OP], b.matrix(a[b.PLACEMENT]))}
        elif not reverse and "mText" in definition:
            text = definition.pop("mText")
            local = inst.relative(text.pop("placement"), a[OP])
            child = "default_" + name
            nodes[child] = {"path": child, "attributes": {OP: local, inst.MTEXT: text}}
            node.setdefault("children", {})["MText"] = child


def check_frames(obj):
    if isinstance(obj, dict):
        b.require(b.PLACEMENT not in obj and not {"origin", "xAxis", "yAxis"} <= obj.keys(),
                  "Unconverted native coordinate frame")
        for value in obj.values():
            check_frames(value)
    elif isinstance(obj, list):
        for value in obj:
            check_frames(value)


def body_keys(nodes, proto, reverse):
    """Use stable child names. JSON object order has no drawing semantics."""
    children = proto["children"]
    body = nodes[children["Body"]]
    if reverse:
        ordered = {}
        for key, target in body["children"].items():
            b.require(key == target, "Invalid Body child name")
            position = str(nodes[target]["attributes"].pop(INDEX))
            b.require(position not in ordered, "Duplicate draw index")
            ordered[position] = target
        b.require(set(ordered) == set(map(str, range(len(ordered)))), "Invalid draw order")
        body["children"] = ordered
        # Rebuild B's internal binding table for its canonical restore check.
        proto["children"] = {"content": body["path"]}
        inst.prototype(nodes, proto["path"], {})
    else:
        group = nodes.pop(children.pop("Attributes"))
        for slot in group["children"].values():
            nodes.pop(slot)
        members = {}
        for pos, target in body["children"].items():
            attrs = nodes[target]["attributes"]
            b.require(INDEX not in attrs, "Multiple draw indices")
            attrs[INDEX] = int(pos)
            members[target] = target
        body["children"] = members
    return body


def convert_bindings(nodes, bodies, reverse):
    source, dest = ("Body", "Attributes") if reverse else ("Attributes", "Body")
    for path, node in list(nodes.items()):
        if "/" not in path:
            continue
        owner, branch, *keys = path.split("/")
        b.require(branch == source and len(keys) <= 1, "Unsupported path override")
        parent = nodes[owner]
        body = bodies[parent["inherits"]["block"]]
        shift = body.get("attributes", {}).get(OP)
        # Extra values without an unambiguous binding stay distinct children.
        for value in ([node] if keys else [nodes[k] for k in node["children"].values()]):
            attrs = value["attributes"]
            if shift:
                # The shared Body translates by -base. Solve local * Body =
                # previousLocal without re-factoring a reflected/sheared frame.
                row = attrs[OP]["transform"][3]
                for k, v in enumerate(inst.rows(shift)[3]):
                    row[k] += v if reverse else -v
        if keys:
            key, = keys
            definition = nodes[key]
            b.require(key in body["children"].values() and inst.DEF in definition["attributes"]
                      and not definition["attributes"][inst.DEF]["flags"].get("constant"),
                      "Override must target a variable ATTDEF in this Body")
            # A plain value explicitly masks an inherited multiline default.
            if "MText" in definition.get("children", {}):
                if reverse and node.get("children") == {"MText": None}:
                    del node["children"]
                elif not reverse and "children" not in node:
                    node["children"] = {"MText": None}
        new = "/".join([owner, dest, *keys])
        b.require(new not in nodes, "Conflicting override")
        node["path"] = new
        nodes[new] = nodes.pop(path)


def convert(graph, reverse):
    nodes = b.index(graph)
    schemas = graph["schemas"]
    if reverse:
        del schemas[INDEX]
        schemas[inst.SLOT] = copy.deepcopy(inst.LOCAL_SCHEMAS[inst.SLOT])
    else:
        del schemas[inst.SLOT]
        schemas[INDEX] = copy.deepcopy(INDEX_SCHEMA)
    bodies = {}
    for node in list(nodes.values()):
        proto = node.get("attributes", {}).get(b.PROTOTYPE)
        if proto:
            bodies[proto] = body_keys(nodes, nodes[proto], reverse)
    if not reverse:
        convert_frames(nodes, False)
    convert_bindings(nodes, bodies, reverse)
    if reverse:
        convert_frames(nodes, True)
    graph["data"] = list(nodes.values())
    if not reverse:
        check_frames(graph["data"])
    return graph


def project(native):
    return convert(inst.project(native), False)


def restore(graph):
    native = inst.restore(convert(copy.deepcopy(graph), True))
    inst.equivalent(inst.snapshot(graph), inst.snapshot(project(native)))
    return native


if __name__ == "__main__":
    inst.main(project, restore, __doc__)

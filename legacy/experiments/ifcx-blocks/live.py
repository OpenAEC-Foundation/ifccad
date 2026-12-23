"""Variant D. Sparse IFCX attributes on C's stable ATTDEF paths."""

import copy
import math

import blocks as b
import direct
import instance as inst

EX, OP = b.EX, b.USD_OP
DEF, VALUE = EX + "definition", EX + "value"
ENTITY = "ifccad::entity"
HEIGHT = EX + "height"
# Object values compose atomically. Keep decorated runs, field records and
# concrete IDs out of the properties that a reset operation may remove.
COMMON = ("height", "style", "layer", "appearance")
TEXT = COMMON + ("tag", "invisible", "horizontal", "vertical", "widthFactor",
                 "effects", "lockPosition")
MULTI = COMMON + ("attachment", "wrapWidth", "visible")
TYPES = {
    "Real": ("height", "widthFactor", "wrapWidth"),
    "Boolean": ("lockPosition", "invisible", "visible"),
    "String": ("tag", "horizontal", "vertical", "attachment"),
    "Reference": ("layer", "style"),
    "Object": ("effects", "appearance", "value", "definition"),
}
SCHEMAS = {EX + key: {"value": {"dataType": kind}}
           for kind, keys in TYPES.items() for key in keys}


def keys(multi):
    return {OP, *(EX + key for key in (MULTI if multi else TEXT))}


def fields(attrs, reverse):
    """Split/join common fields. Missing optional CAD effects stay absent."""
    multi = inst.MTEXT in attrs
    if multi:
        obj = attrs[inst.MTEXT]
    else:
        for original, split in [(inst.DEF, DEF), (inst.ATTR, VALUE)]:
            if (split if reverse else original) in attrs:
                obj = attrs.pop(split if reverse else original)
                attrs[original if reverse else split] = obj
                break
        else:
            return

    text = obj["text"]

    def move(record, key):
        prop = EX + key
        if reverse:
            b.require(key not in record and prop in attrs, f"Missing or duplicate {prop}")
            record[key] = attrs.pop(prop)
        else:
            attrs[prop] = record.pop(key)

    def group(record, name, members):
        prop = EX + name
        if reverse:
            group_data = attrs.pop(prop)
            b.require(set(group_data) <= set(members) and not record.keys() & group_data.keys(),
                      f"Invalid {prop}")
            record.update(group_data)
        else:
            attrs[prop] = {k: record.pop(k) for k in members if k in record}

    move(text, "style")
    if multi:
        for key in ("attachment", "height", "wrapWidth"):
            move(text, key)
        for key in ("layer", "visible"):
            move(obj, key)
        group(obj, "appearance", ("appearance",))
    else:
        entity = attrs.setdefault(ENTITY, {})
        move(entity, "layer")
        group(entity, "appearance", ("appearance", "visible", "linePatternScale"))
        if not reverse and not entity:
            del attrs[ENTITY]
        for key in ("tag", "lockPosition"):
            move(obj, key)
        move(obj["flags"], "invisible")
        group(text, "effects", ("rotation", "backward", "upsideDown", "obliqueAngle"))
        layout = text["layout"]
        b.require(layout["kind"] == "anchored", "Variant D requires anchored attribute text")
        for key in ("height", "horizontal", "vertical", "widthFactor"):
            move(layout, key)


def bound(nodes):
    """Yield only unambiguous bindings. A tag is never a binding."""
    for path, node in list(nodes.items()):
        if VALUE not in node.get("attributes", {}) or "/" not in path:
            continue
        owner, *tail = path.split("/")
        proto = nodes[owner]["inherits"]["block"]
        target = nodes[proto]
        if b.BLOCK in target.get("attributes", {}):
            key, = tail
            members = target["children"]
        else:
            branch, key = tail
            b.require(branch == "Body", "Invalid prototype path")
            members = nodes[target["children"]["Body"]]["children"]
        definition = nodes[key]
        b.require(members.get(key) == key and
                  DEF in definition["attributes"] and
                  not definition["attributes"][DEF]["flags"]["constant"],
                  f"Invalid definition target {path}")
        yield node, definition, proto


def links(nodes):
    for node, definition, proto in bound(nodes):
        yield node, definition, proto, False
        path = node["path"] + "/MText"
        if path in nodes:
            default = definition.get("children", {}).get("MText")
            b.require(default and not node.get("children"), "Invalid MText override")
            yield nodes[path], nodes[default], proto, True


def project(native):
    """Import a snapshot conservatively, including overrides equal to defaults."""
    graph = direct.project(native)
    graph["schemas"].update(copy.deepcopy(SCHEMAS))
    nodes = b.index(graph)
    for n in nodes.values():
        fields(n.get("attributes", {}), False)
    for n, definition, _ in bound(nodes):
        child = n.get("children", {}).get("MText")
        if child and definition.get("children", {}).get("MText"):
            # Override the inherited child instead of replacing its subtree.
            del n["children"]
            path = n["path"] + "/MText"
            value = nodes.pop(child)
            value["path"] = path
            nodes[path] = value
    graph["data"] = list(nodes.values())
    return graph


def flatten_inherited_text(nodes, value):
    """Factor a planar, orthogonal inherited TEXT frame at the CAD boundary."""
    owner = nodes[value["path"].split("/")[0]]
    insert = owner["attributes"][OP]
    proto = nodes[owner["inherits"]["block"]]
    body = nodes[proto["children"]["Body"]]
    base = body.get("attributes", {}).get(OP)
    attrs = value["attributes"]
    x, y, z, p = inst.rows(insert)
    u, v, w, offset = inst.rows(attrs[OP])
    if base:
        offset = [a + b0 for a, b0 in zip(offset, inst.rows(base)[3])]
    def apply(axis):
        return [inst.dot(axis, col) for col in zip(x, y, z)]
    u, v, w = map(apply, (u, v, w))
    origin = [a + t for a, t in zip(apply(offset), p)]
    sx, sy = math.hypot(*u), math.hypot(*v)
    if max(abs(sx-1), abs(sy-1), abs(inst.dot(u, v)), math.dist(b.cross(u, v), w)) < 1e-12:
        return  # ordinary rigid frame already supported by variant C
    b.require(not value.get("children", {}).get("MText"),
              "Keep explicit NOTE frames for scaled or reflected MText")
    effects = attrs[EX + "effects"]
    b.require(sx > 0 and sy > 0 and u[2] == v[2] == 0 and w == [0, 0, 1]
              and abs(inst.dot(u, v)) < 1e-12*sx*sy
              and not effects.get("rotation") and not effects.get("obliqueAngle"),
              "Unsupported inherited text shear, rotation or 3D basis")
    factors = owner["attributes"].get(b.FACTORS, {})
    if factors.get("scale", [1])[0] < 0:
        sx = -sx
    if b.cross(u, v)[2] * sx < 0:
        sy = -sy
    effects["rotation"] = math.atan2(u[1]/sx, u[0]/sx)
    effects["backward"] = effects.get("backward", False) ^ (sx < 0)
    effects["upsideDown"] = effects.get("upsideDown", False) ^ (sy < 0)
    attrs[HEIGHT] *= abs(sy)
    attrs[EX + "widthFactor"] *= abs(sx/sy)
    # C expects a frame relative to the INSERT and the shared base translation.
    frame = {"origin": origin, "xAxis": [1., 0., 0.], "yAxis": [0., 1., 0.]}
    local = inst.relative(frame, insert)
    if base:
        for j, t in enumerate(inst.rows(base)[3]):
            local["transform"][3][j] -= t
    attrs[OP] = local


def restore(graph):
    """Resolve shared fields at the CAD boundary without editing the sparse graph."""
    file = copy.deepcopy(graph)
    for key, schema in SCHEMAS.items():
        b.require(file["schemas"].pop(key) == schema, f"Changed declaration {key}")
    nodes = b.index(file)
    inherited = []
    for value, definition, _, multi in links(nodes):
        attrs = value["attributes"]
        if not multi and OP not in attrs:
            inherited.append(value)
        for key in keys(multi):
            if key not in attrs:
                attrs[key] = copy.deepcopy(definition["attributes"][key])
        if multi:
            path = value["path"]
            parent = nodes[path.removesuffix("/MText")]
            target = "embedded_" + parent["attributes"][inst.ID]
            b.require(target not in nodes, "Duplicate MText")
            parent["children"] = {"MText": target}
            value["path"] = target
            nodes[target] = nodes.pop(path)
    for value in inherited:
        flatten_inherited_text(nodes, value)
    for n in nodes.values():
        fields(n.get("attributes", {}), True)
    file["data"] = list(nodes.values())
    return direct.restore(file)


def reset(graph, path, properties=None):
    """Restore inheritance for a single bound Text or MText occurrence."""
    for value, _, _, multi in links(b.index(graph)):
        if value["path"] == path:
            chosen = keys(multi) if properties is None else set(properties)
            b.require(chosen <= keys(multi), "A reset cannot remove values or identity")
            for key in chosen:
                value["attributes"].pop(key, None)
            return
    raise ValueError(f"No explicit binding for {path}")


def sync(graph, block, properties=None, *, keep_multiline_frames=False):
    """Return a new graph. Reset shared properties on this definition's bound values."""
    result = copy.deepcopy(graph)
    nodes = b.index(result)
    attrs = nodes[block]["attributes"]
    b.require(b.BLOCK in attrs, "Expected a block definition")
    proto = attrs.get(b.PROTOTYPE, block)
    selected = None if properties is None else set(properties)
    if selected is not None:
        b.require(selected <= keys(True) | keys(False), "Unknown or protected property")
    for value, _, owner, multi in links(nodes):
        if owner == proto:
            chosen = keys(multi)
            if selected is not None:
                chosen &= selected
            if keep_multiline_frames and (multi or value.get("children", {}).get("MText")
                                          or value["path"] + "/MText" in nodes):
                chosen.discard(OP)
            for key in chosen:
                value["attributes"].pop(key, None)
    return result


if __name__ == "__main__":
    inst.main(project, restore, __doc__)

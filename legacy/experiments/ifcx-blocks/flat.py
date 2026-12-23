"""Variant F. Identify occurrences from inherits.block on the authored graph."""

import copy
import math

import blocks as b
import instance as inst
import live

OP = b.USD_OP
LINE = "ifccad::geom::lineSegment"


def translate(point, base, reverse):
    """Guard against losing a small offset next to a large CAD coordinate."""
    for j, component in enumerate(base):
        delta = component if reverse else -component
        value = point[j] + delta
        b.require(math.isfinite(value) and abs((value - delta) - point[j]) <= 1e-10,
                  "Base conversion loses coordinate precision")
        point[j] = value


def rebase(node, base, reverse, *, override=False):
    if not any(base):
        return
    attrs = node["attributes"]
    if OP in attrs:
        translate(attrs[OP]["transform"][3], base, reverse)
    elif override:
        # A sparse value already follows the rebased definition frame.
        return
    elif LINE in attrs:
        for endpoint in ("start", "end"):
            translate(attrs[LINE][endpoint], base, reverse)
    else:
        raise ValueError(f"No base conversion for {node['path']}")


def occurrences(graph):
    """Index source IDs before IFCX composition propagates blockDefinition."""
    b.require(b.INSERT not in graph["schemas"], "Obsolete insert declaration")
    nodes = b.index(graph)
    result = {}
    for name, node in nodes.items():
        attrs = node.get("attributes", {})
        b.require(b.INSERT not in attrs, f"Obsolete insert marker on {name}")
        refs = node.get("inherits", {})
        b.require(isinstance(refs, dict), f"Invalid inherits on {name}")
        if "block" not in refs:
            continue
        target = refs["block"]
        b.require(isinstance(target, str) and target in nodes and
                  b.BLOCK in nodes[target].get("attributes", {}),
                  f"Invalid block definition target for {name}")
        b.require(b.BLOCK not in attrs and "/" not in name and "/" not in target,
                  f"Invalid block occurrence {name}")
        b.require(OP in attrs and live.ENTITY in attrs, f"Missing placement or entity on {name}")
        result[name] = target
    return result


def convert(graph, reverse):
    """Use D as a reversible in-memory bridge to the native CAD adapter."""
    out = copy.deepcopy(graph)
    nodes = b.index(out)
    if reverse:
        b.require(b.PROTOTYPE not in out["schemas"], "Mixed block representations")
        # D's legacy marker exists only on this private adapter copy.
        refs = occurrences(out)
        for key in (b.PROTOTYPE, b.INSERT):
            out["schemas"][key] = copy.deepcopy(b.SCHEMAS[key])
    else:
        for key in (b.PROTOTYPE, b.INSERT):
            del out["schemas"][key]
        refs = {name: n["inherits"]["block"] for name, n in nodes.items()
                if "block" in n.get("inherits", {})}

    bases, targets = {}, {}
    for key, block in list(nodes.items()):
        attrs = block.get("attributes", {})
        if b.BLOCK not in attrs:
            continue
        base = attrs[b.BLOCK]["basePoint"]
        proto = "prototype_" + key
        body = "content_" + key if any(base) else "geometry_" + proto
        if reverse:
            b.require(proto not in nodes and body not in nodes and b.PROTOTYPE not in attrs,
                      "Unexpected prototype or Body")
            members = block.pop("children")
            generated = b.make_prototype(key, members, attrs)
            nodes[proto] = {"path": proto, "children": {"Body": body}}
            nodes[body] = generated[1] if any(base) else {"path": body, "children": members}
        else:
            b.require(attrs.pop(b.PROTOTYPE) == proto and
                      nodes.pop(proto)["children"] == {"Body": body}, "Invalid prototype")
            members = nodes.pop(body)["children"]
            block["children"] = members
        for name, child in members.items():
            b.require(name == child, "Expected stable entity names")
            rebase(nodes[child], base, reverse)
        targets[key if reverse else proto] = proto if reverse else key
        bases[key] = base

    # An unbound CAD value is an additional child, never a match by tag.
    owners = {}
    for name, target in refs.items():
        node = nodes[name]
        b.require(target in targets, "Unknown block definition")
        if reverse:
            node["attributes"][b.INSERT] = True
        else:
            b.require(node["attributes"].pop(b.INSERT, None) is True, "Invalid D occurrence")
        node["inherits"]["block"] = targets[target]
        base = bases[target if reverse else targets[target]]
        owners[name] = base
        path = name + "/Body"
        if reverse:
            extra = node.pop("children", {})
            if extra:
                b.require(path not in nodes, "Unexpected Body override")
                nodes[path] = {"path": path, "children": extra}
        else:
            extra = nodes.pop(path, {}).get("children", {})
            if extra:
                node["children"] = extra
        for label, child in extra.items():
            b.require(label == "extra_" + child and live.VALUE in nodes[child]["attributes"],
                      "Only detached values may be extra INSERT children")
            rebase(nodes[child], base, reverse)

    for path, node in list(nodes.items()):
        if "/" not in path:
            continue
        owner, *tail = path.split("/")
        b.require(owner in owners, "Unknown override owner")
        if not reverse:
            b.require(tail.pop(0) == "Body", "Invalid D path")
        elif tail == ["Body"]:
            continue  # transient node for detached CAD values
        b.require(len(tail) == 1 or (len(tail) == 2 and tail[1] == "MText"),
                  "Unsupported override path")
        if len(tail) == 1:
            b.require(live.VALUE in node.get("attributes", {}), "Expected concrete value")
            rebase(node, owners[owner], reverse, override=True)
        # Embedded text stays relative to the parent value.
        dest = "/".join([owner, "Body", *tail] if reverse else [owner, *tail])
        b.require(dest not in nodes, "Duplicate override path")
        node["path"] = dest
        nodes[dest] = nodes.pop(path)
    out["data"] = list(nodes.values())
    if not reverse:
        occurrences(out)
    return out


def from_live(graph):
    return convert(graph, False)


def project(native):
    return from_live(live.project(native))


def restore(graph):
    expanded = convert(graph, True)
    inst.equivalent(inst.snapshot(graph), inst.snapshot(from_live(expanded)))
    return live.restore(expanded)


if __name__ == "__main__":
    inst.main(project, restore, __doc__)

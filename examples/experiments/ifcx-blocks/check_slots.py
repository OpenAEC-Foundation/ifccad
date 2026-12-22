"""One-to-one CAD ownership with independent child keys on the variant F fixture."""

import argparse
import copy
from pathlib import Path

import blocks as b
import check
import check_flat
import identity as uid
import live


def separate(graph, issuer):
    """Upgrade the earlier authored example once. Resolve override segments before editing."""
    nodes = b.index(graph)
    slots = b.unique((child, issuer.new()) for node in nodes.values()
                     for child in node.get("children", {}).values())
    for path, node in nodes.items():
        owner, *tail = path.split("/")
        if not tail:
            continue
        target = nodes[owner]["inherits"]["block"]
        address = [owner]
        for name in tail:
            target = nodes[target]["children"][name]
            address.append(slots[target])
        node["path"] = "/".join(address)
    for node in nodes.values():
        if "children" in node:
            children = node["children"]
            attrs = node["attributes"]
            if uid.DRAW in attrs:
                attrs[uid.DRAW] = [slots[children[k]] for k in attrs[uid.DRAW]]
            node["children"] = {slots[v]: v for v in children.values()}
    b.index(graph)
    return slots


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--ifc5", required=True, help="IFC5 checkout or - for pinned source on stdin")
    args = parser.parse_args()
    args.folder.mkdir()
    source = check_flat.stages()["edited"]
    bridge = uid.Bridge(source)
    graph = bridge.project(source)
    ids = bridge.ids
    issuer = uid.Issuer(ids.values())
    slots = separate(graph, issuer)
    graph["imports"][graph["imports"].index(uid.PROFILE)] = {
        "uri": "urn:example:ifccad:experiment:flat-slots"}
    base = args.folder / "slots.ifcx"
    b.write(base, graph)
    graph = b.read(base)
    nodes = b.index(graph)
    block = ids["d1_block_1"]
    owner = ids["d1_e63"]
    code = ids["d1_e172"]
    circle = ids["d1_e171"]
    order = nodes[block]["attributes"][uid.DRAW]

    def replace(target, child, changed):
        alternative = copy.deepcopy(nodes[child])
        alternative["path"] = issuer.new()
        alternative["attributes"].update(changed)
        return [alternative, {"path": target, "children": {slots[child]: alternative["path"]}}]

    # Replacing a child and reordering are independent, even when layered.
    geometry = replace(owner, circle, {})
    shape = geometry[0]["attributes"]["ifccad::geom::circle"]
    shape["radius"] *= 2
    reorder = [{"path": block, "attributes": {uid.DRAW: order[::-1]}}]
    compatible = replace(owner, code, {live.HEIGHT: 7})
    incompatible = replace(owner, code, {b.EX + "tag": "OTHER"})
    drop = [{"path": owner, "children": {slots[code]: None},
             "attributes": {uid.DRAW: [k for k in order if k != slots[code]]}}]
    b.write(args.folder / "retarget.json", geometry)
    b.write(args.folder / "reorder.json", reorder)
    b.write(args.folder / "changed-tag.json", incompatible)
    check.compose(args.ifc5, dict(graph=graph, ids=ids, slots=slots, geometry=geometry,
                                  reorder=reorder, compatible=compatible,
                                  incompatible=incompatible, drop=drop), "compose_slots.ts")


if __name__ == "__main__":
    main()

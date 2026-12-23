"""Exercise authored variant F identities, stronger layers and 0.15 readback."""

import argparse
import copy
from pathlib import Path
import uuid

import blocks as b
import check
import check_flat
import check_live
import exchange
import flat
import identity as uid
import instance as inst
import live


def verify_session():
    writer = uid.Issuer()
    first = uuid.UUID(writer.new())
    writer.counter = uid.MAX - 1
    last, rollover = uuid.UUID(writer.new()), uuid.UUID(writer.new())
    assert first.bytes[:12] == last.bytes[:12] != rollover.bytes[:12]
    assert last.int & uid.MAX == uid.MAX and rollover.int & uid.MAX == 1
    assert all(v.version == 8 for v in (first, last, rollover))


def roundtrip(name, source, bridge, folder, viewer, native):
    graph = bridge.project(source)
    target = folder / (name + ".ifcx")
    b.write(target, graph)
    reopened = b.read(target)
    assert graph == reopened
    restored = bridge.restore(reopened)
    assert source == restored
    assert bridge.project(restored) == graph
    result = flat.restore(restored)
    inst.equivalent(inst.snapshot(result), inst.snapshot(native))
    materialized = folder / (name + "-native.ifcx")
    b.write(materialized, result)
    b.verify_native(viewer, materialized)
    return reopened


def patch(path, order):
    return {"path": path, "attributes": {uid.DRAW: order}}


def layers(graph, bridge, folder, suite, viewer):
    names = bridge.ids
    model, definition, first = (names[k] for k in ("d1_layout_1", "d1_block_1", "d1_e63"))
    nodes = b.index(graph)
    layout = nodes[model]["attributes"][uid.DRAW]
    members = nodes[definition]["attributes"][uid.DRAW]
    assert layout == [names[f"d1_e{63+3*j}"] for j in range(6)]
    assert members == [names[f"d1_e{i}"] for i in range(170, 174)]
    heights, notes = check_live.expected("edited")
    base = dict(graph=graph, ids=names, heights=heights, notes=notes)

    def case(name, *edits, model_order=layout, block_order=members, local=None, **changes):
        expected = dict(layout=model_order, block=block_order)
        if local is not None:
            expected[first] = local
        suite[name] = {**base, "layers": edits, "expected": expected, **changes}

    reverse = [patch(model, layout[::-1]), patch(definition, members[::-1])]
    case("reorder", reverse, model_order=layout[::-1], block_order=members[::-1])
    reordered = copy.deepcopy(graph)
    for change in reverse:
        b.index(reordered)[change["path"]]["attributes"].update(change["attributes"])
    assert b.index(reordered).keys() == nodes.keys()
    restored = bridge.restore(reordered)
    assert bridge.project(restored) == reordered
    materialized = flat.restore(restored)
    native = b.index(materialized)
    for path, order in [("/cad/d1/layout/1", layout), ("/cad/d1/block/1", members)]:
        children = native[path]["children"]
        assert [children[str(i)] for i in range(len(order))] == [
            b.native_path(bridge.aliases[k]) for k in reversed(order)]
    path = folder / "reordered-native.ifcx"
    b.write(path, materialized)
    b.verify_native(viewer, path)

    override = [{"path": first + "/" + names["d1_e172"], "attributes": {live.HEIGHT: 9.0}}]
    case("occurrence-override", reverse, override, model_order=layout[::-1],
         block_order=members[::-1], heights=[9, *heights[1:]])
    # Reordering twice is structurally valid but silently replaces the first edit.
    rotated = members[1:] + members[:1]
    case("two-reorders", reverse, [patch(definition, rotated)],
         model_order=layout[::-1], block_order=rotated)
    hide = {"path": first, "children": {members[0]: None}}
    case("remove-inherited", [hide, patch(first, members[1:])], local=members[1:])
    case("remove-with-stale-order", [hide], reject="invalid drawOrder")
    case("local-order", [patch(first, members[::-1])], local=members[::-1])
    b.write(folder / "reorder.json", reverse)
    b.write(folder / "override.json", override)

    # Two independent authors see the same saved base. Both start at counter 1.
    def insert():
        key = uid.Issuer(names.values()).new()
        child = copy.deepcopy(nodes[members[0]])
        child["path"] = key
        updated = [members[0], key, *members[1:]]
        edge = {"path": definition, "children": {key: key}}
        return key, [child, edge, patch(definition, updated)], updated

    a, left, order_a = insert()
    c, right, order_c = insert()
    assert a != c and a.endswith("00000001") and c.endswith("00000001")
    case("new-child", left, block_order=order_a)
    case("other-writer", right, block_order=order_c)
    case("stale-order", left[:2], reject="invalid drawOrder")
    case("parallel-edits", left, right, reject="invalid drawOrder")
    case("stale-local-order", [patch(first, members)], left, reject="invalid drawOrder")
    combined = [members[0], a, c, *members[1:]]
    resolution = [patch(definition, combined)]
    case("resolved", left, right, resolution, block_order=combined)
    b.write(folder / "two-writers.json", [left, right, resolution])
    case("duplicate-key", [patch(model, [layout[0], *layout[:-1]])], reject="invalid drawOrder")
    case("wrong-key", [{"path": model, "children": {layout[0]: layout[1]}}],
         reject="wrong child key")
    case("unreachable", [{"path": first + "/" + model, "attributes": {live.HEIGHT: 9}}],
         reject="dangling override")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--viewer", type=Path, required=True)
    parser.add_argument("--ifc5", required=True, help="IFC5 checkout or - for pinned source on stdin")
    args = parser.parse_args()
    b.require(__debug__, "Run without Python optimization")
    folder, viewer = args.folder, args.viewer
    folder.mkdir()
    verify_session()
    suite = {}
    stages = check_flat.stages()
    bridge = uid.Bridge(stages["before"])
    controls = check_live.stages()
    for stage, source in stages.items():
        native = live.restore(controls[stage])
        check_live.verify_native(stage, native)
        graph = roundtrip(stage, source, bridge, folder, viewer, native)
        heights, notes = check_live.expected(stage)
        nodes = b.index(graph)
        expected = {k: nodes[bridge.ids[v]]["attributes"][uid.DRAW] for k, v in
                    [("layout", "d1_layout_1"), ("block", "d1_block_1")]}
        suite[stage] = dict(graph=graph, ids=bridge.ids, expected=expected, heights=heights, notes=notes)
    paths = [set(b.index(suite[k]["graph"])) for k in stages]
    assert paths[0] == paths[1] == paths[2]
    layers(suite["edited"]["graph"], bridge, folder, suite, viewer)

    for name, path in [("nested", check.FIXTURES / "hello-nested-blocks.ifcx"),
                       ("attributes", check.SAMPLES / "attributes.ifcx")]:
        native = b.read(path)
        source = flat.project(native)
        bridge = uid.Bridge(source)
        graph = roundtrip(name, source, bridge, folder, viewer, native)
        suite[name] = dict(graph=graph, ids=bridge.ids, nested=name == "nested")
    # A nested override follows child keys across two levels of inheritance.
    nested = suite["nested"]
    ids = nested["ids"]
    path = "/".join(ids[k] for k in ("d1_e3", "d1_e7", "d1_e6"))
    edit = [{"path": path, "attributes": {flat.LINE: {"start": [0, 0, 0], "end": [7, 0, 0]}}}]
    suite["nested-override"] = dict(nested, layers=[edit], end=7)
    b.write(folder / "nested-override.json", edit)

    # A detached value has the same tag as a definition but no binding.
    native = exchange.gallery()
    code = b.index(native)["/cad/d1/e64"]["attributes"][inst.ATTR]
    del code["definition"]
    code["text"]["content"][0]["text"] = "d1_e172"  # looks like an alias
    source = flat.project(native)
    bridge = uid.Bridge(source)
    graph = roundtrip("detached", source, bridge, folder, viewer, native)
    suite["detached"] = dict(graph=graph, ids=bridge.ids, detached=True)
    check.compose(args.ifc5, suite, "compose_uuid.ts")
    print(len(suite), "composition cases and 7 strict native readbacks passed")


if __name__ == "__main__":
    main()

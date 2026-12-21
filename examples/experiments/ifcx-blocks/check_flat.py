"""Direct block definitions. Write AC1032 once, then inspect the same files."""

import argparse
import copy
from pathlib import Path

import blocks as b
import check
import check_exchange as cad
import check_live as d
import exchange
import flat
import instance as inst
import live


def stages():
    before = flat.from_live(d.gallery())
    edited = copy.deepcopy(before)
    live.reset(edited, "d1_e69/d1_e172", [live.HEIGHT])
    d.a(edited, d.CODE)[live.HEIGHT] = 3.5
    d.a(edited, "default_"+d.NOTE)[live.HEIGHT] = 1.75
    synced = live.sync(edited, d.BLOCK, keep_multiline_frames=True)
    return dict(before=before, edited=edited, synced=synced)


def no_wrappers(graph):
    nodes = b.index(graph)
    roles = flat.occurrences(graph)
    assert b.PROTOTYPE not in graph["schemas"] and b.INSERT not in graph["schemas"]
    for path, node in nodes.items():
        assert not path.startswith(("prototype_", "content_", "geometry_"))
        assert "Body" not in path.split("/") and "Body" not in node.get("children", {})
        attrs = node.get("attributes", {})
        assert b.PROTOTYPE not in attrs and b.INSERT not in attrs
        if b.BLOCK in attrs:
            assert node["children"] and "inherits" not in node
        if path in roles:
            target = nodes[node["inherits"]["block"]]
            assert b.BLOCK in target["attributes"] and b.BLOCK not in attrs
            assert not (node.get("children", {}).keys() & target["children"].keys())


def check_roles():
    graph = stages()["edited"]
    expected = {f"d1_e{63+3*j}": d.BLOCK for j in range(6)}
    assert flat.occurrences(graph) == expected
    # Classification is independent of member order and the existence of
    # unrelated inheritance. Only block is reserved for an occurrence.
    graph["data"].reverse()
    b.index(graph)["d1_e170"]["inherits"] = {"other": d.BLOCK}
    assert flat.occurrences(graph) == expected
    for case in ("unknown", "geometry", "self", "dual", "marker", "declaration", "noFrame"):
        bad = copy.deepcopy(graph)
        node = b.index(bad)["d1_e78"]
        if case in ("unknown", "geometry", "self"):
            node["inherits"]["block"] = {"unknown": "missing", "geometry": "d1_e170",
                                         "self": "d1_e78"}[case]
        elif case == "dual":
            node["attributes"][b.BLOCK] = d.a(bad, d.BLOCK)[b.BLOCK]
        elif case == "marker":
            node["attributes"][b.INSERT] = True
        elif case == "declaration":
            bad["schemas"][b.INSERT] = b.SCHEMAS[b.INSERT]
        else:
            del node["attributes"][live.OP]
        try:
            flat.occurrences(bad)
        except ValueError:
            continue
        raise AssertionError(f"Invalid occurrence accepted: {case}")


def write_pair(viewer, graph, folder, expected):
    folder.mkdir(parents=True)
    no_wrappers(graph)
    b.write(folder/"flat.ifcx", graph)
    result = flat.restore(b.read(folder/"flat.ifcx"))
    inst.equivalent(inst.snapshot(result), inst.snapshot(expected))
    source = folder/"materialized.ifcx"
    b.write(source, result)
    b.verify_native(viewer, source)
    for fmt in ("dwg", "dxf"):
        exchange.exchange(viewer, source, folder, fmt)


def write_samples(folder, viewer):
    folder.mkdir()
    controls = d.stages()
    for stage, graph in stages().items():
        reference = live.restore(controls[stage])
        d.verify_native(stage, reference)
        write_pair(viewer, graph, folder/stage, reference)
    attrs = b.read(check.SAMPLES/"attributes.ifcx")
    write_pair(viewer, flat.project(attrs), folder/"attributes"/"instance", attrs)
    b.write(folder/"attributes"/"source.ifcx", attrs)


def check_bases(folder, viewer, suite):
    nested = b.read(check.FIXTURES/"hello-nested-blocks.ifcx")
    for name in ("nested", "large-base"):
        source = copy.deepcopy(nested)
        if name == "large-base":
            original = b.index(source)
            large = float(2**54)
            original["/cad/d1/block/1"]["attributes"][b.BLOCK]["basePoint"][0] = large
            line = original["/cad/d1/e6"]["attributes"][flat.LINE]
            line["start"][0], line["end"][0] = large, large+4
            insert = original["/cad/d1/e7"]["attributes"][b.INSTANCE]
            insert["transform"]["placement"]["origin"][0] = 1.
            assert large + (1.-large) == 0.
        graph = flat.project(source)
        no_wrappers(graph)
        restored = flat.restore(graph)
        inst.equivalent(inst.snapshot(source), inst.snapshot(restored))
        cad.strict(viewer, restored)
        suite[name] = cad.case_data(graph, source)
    # A distant endpoint that cannot be shifted reversibly must fail explicitly.
    line["start"][0] = 1.
    try:
        flat.project(source)
    except ValueError as exc:
        assert "precision" in str(exc)
    else:
        raise AssertionError("Irreversible subtraction accepted")

    native = b.read(folder/"attributes"/"source.ifcx")
    target = folder/"attributes"/"instance"
    graph = b.read(target/"flat.ifcx")
    assert flat.project(native) == graph
    inst.equivalent(inst.snapshot(native), inst.snapshot(flat.restore(graph)))
    inst.equivalent(inst.snapshot(native), inst.snapshot(b.read(target/"materialized.ifcx")))
    assert len(list(live.bound(b.index(graph)))) == 32
    suite["attributes"] = cad.case_data(graph, native)
    assert d.a(graph, "d1_e44")[live.OP]["transform"][3][:3] == [0, 0, 0]
    # The first CODE inherits its frame again. The base is already subtracted.
    reset = copy.deepcopy(graph)
    live.reset(reset, "d1_e1/d1_e44", [live.OP])
    result = flat.restore(reset)
    cad.strict(viewer, result)
    suite["attributes-reset"] = cad.case_data(reset, result)
    for file in ("entities.ifcx", "house.ifcx", "hello-paper-layouts.ifcx"):
        base = check.FIXTURES if file.startswith("hello-") else check.SAMPLES
        src = b.read(base/file)
        sample = flat.project(src)
        no_wrappers(sample)
        inst.equivalent(inst.snapshot(src), inst.snapshot(flat.restore(sample)))


def check_all(folder, viewer, ifc5, control):
    suite, report = {}, {}
    check_bases(folder, viewer, suite)
    assert b.read(control/"attributes"/"source.ifcx") == b.read(folder/"attributes"/"source.ifcx")
    report["nonzeroBase"] = cad.compare(folder, suite, viewer, flat,
                                        cases=("attributes",), control_root=control)
    for stage, graph in stages().items():
        target = folder/stage
        assert graph == b.read(target/"flat.ifcx")
        no_wrappers(graph)
        native = b.read(target/"materialized.ifcx")
        inst.equivalent(inst.snapshot(native), inst.snapshot(flat.restore(graph)))
        d.verify_native(stage, native)
        heights, notes = d.expected(stage)
        suite[stage] = dict(graph=graph, heights=heights, notes=notes)
        report[stage] = dict(localHeights=heights, noteHeights=notes)
        for fmt in ("dwg", "dxf"):
            report[stage][fmt] = d.inspect_return(target, fmt, viewer, suite, flat)
            no_wrappers(suite[stage+"-"+fmt]["graph"])

    edited = suite["edited"]["graph"]
    changed = copy.deepcopy(edited)
    d.a(changed, d.CODE)[live.HEIGHT] = 6.
    result = flat.restore(changed)
    cad.strict(viewer, result)
    heights = [v[inst.ATTR]["text"]["layout"]["height"] for v in d.snapshot(result).values()
               if v[inst.ATTR]["tag"] == "CODE"]
    assert heights == [6., 2.5, 6., 6., 6., 4.]
    report["edited"]["liveAfterDefinitionHeight6"] = heights
    suite["live6"] = dict(graph=changed, heights=heights, notes=d.expected("edited")[1])
    full = live.sync(edited, d.BLOCK)
    suite["full"] = dict(graph=full, heights=d.expected("synced")[0], notes=d.expected("synced")[1])
    try:
        flat.restore(full)
    except ValueError as exc:
        assert "MText" in str(exc)
    else:
        raise AssertionError("Unsupported inherited MText accepted")
    check.compose(ifc5, suite, "compose_live.ts")
    b.write(folder/"comparison.json", report)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--viewer", required=True, type=Path)
    parser.add_argument("--ifc5")
    parser.add_argument("--control", type=Path, help="Original exchange.py output with direct controls")
    args = parser.parse_args()
    b.require(__debug__, "Run without -O")
    check_roles()
    if args.ifc5 and args.control:
        check_all(args.folder, args.viewer, args.ifc5, args.control)
    elif not args.ifc5 and not args.control:
        write_samples(args.folder, args.viewer)
    else:
        parser.error("Pass --control and --ifc5 together")


if __name__ == "__main__":
    main()

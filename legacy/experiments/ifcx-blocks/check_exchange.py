"""Check semantic records for the two bounded test drawings, without CAD handles."""

from collections import Counter
import copy
import hashlib
import math
from pathlib import Path
import argparse
import tempfile

import check

import blocks as b
import instance as inst


def records(file):
    nodes = b.index(file)
    refs = {}
    owners = []
    for path, n in nodes.items():
        a = n["attributes"]
        for role in ["layer", "textStyle", "annotationScale", "blockDefinition"]:
            key = "ifccad::" + role
            if key in a:
                refs[path] = a[key]["name"]
        if "ifccad::geom::lineSegment" in a:
            refs[path] = a["ifccad::geom::lineSegment"]
        if inst.DEF in a:
            refs[path] = a[inst.DEF]["tag"]
        if "ifccad::layout" in a or b.BLOCK in a:
            owners.append(n)

    def resolve(value):
        if isinstance(value, dict):
            return {k: resolve(v) for k, v in value.items()}
        if isinstance(value, list):
            return [resolve(v) for v in value]
        if isinstance(value, str):
            return refs.get(value, value)
        return value

    def attribute(node, role):
        a = resolve(node["attributes"])
        t = a[role]["text"]
        t.setdefault("rotation", 0)
        t.setdefault("backward", False)
        t.setdefault("upsideDown", False)
        return a

    results = {}
    for owner in owners:
        attrs = owner["attributes"]
        scope = ("Block " + attrs[b.BLOCK]["name"] if b.BLOCK in attrs
                 else attrs["ifccad::layout"].get("name", "Model"))
        if b.BLOCK in attrs:
            results[scope + "/base"] = attrs[b.BLOCK]["basePoint"]
        rank = Counter()
        for key in sorted(owner.get("children", {}), key=int):
            node = nodes[owner["children"][key]]
            a = node["attributes"]
            if inst.DEF in a:
                results[f"{scope}/attdef{rank['def']}"] = attribute(node, inst.DEF)
                rank["def"] += 1
            if b.INSTANCE in a:
                label = f"{scope}/insert{rank['ins']}"
                rank["ins"] += 1
                info = resolve(a[b.INSTANCE])
                info["transform"].setdefault("rotation", 0)
                info["transform"].setdefault("scale", [1, 1, 1])
                results[label] = info
                for pos, ref in node.get("children", {}).items():
                    results[f"{label}/value{pos}"] = attribute(nodes[ref], inst.ATTR)
    return results


def differences(a, d, path=""):
    if isinstance(a, dict) and isinstance(d, dict):
        for k in sorted(a.keys() | d.keys()):
            p = path + "/" + k
            if k not in a or k not in d:
                yield p, a.get(k), d.get(k)
            else:
                yield from differences(a[k], d[k], p)
    elif isinstance(a, list) and isinstance(d, list) and len(a) == len(d):
        for k, (x, y) in enumerate(zip(a, d)):
            yield from differences(x, y, path + "/" + str(k))
    elif type(a) in (float, int) and type(d) in (float, int):
        if abs(a - d) > 1e-10:
            yield path, a, d
    elif a != d:
        yield path, a, d


def compare(root, suite, viewer, adapter, *, cases=("scales", "attributes"), control_root=None):
    output = {}
    for case in cases:
        folder = root / case
        source = records(b.read(folder / "source.ifcx"))
        values = [k for k in source if inst.ATTR in source[k]]
        defs = [k for k in source if inst.DEF in source[k]]
        assert (len(values), len(defs)) == ((12, 2) if case == "scales" else (32, 9))
        for fmt in ("dwg", "dxf"):
            baseline = (control_root or root) / case / "control"
            for route in [folder / "instance", baseline]:
                diag = b.read(route / (fmt + "-diagnostics.json"))
                raw = (route / ("drawing." + fmt)).read_bytes()
                assert hashlib.sha256(raw).hexdigest() == diag["sha256"]
                assert diag["check"]["expected"] == diag["check"]["actual"]
            native = b.read(folder / "instance" / (fmt + ".ifcx"))
            control = records(b.read(baseline / (fmt + ".ifcx")))
            returned = records(native)
            graph = adapter.project(native)
            restored = adapter.restore(graph)
            inst.equivalent(inst.snapshot(native), inst.snapshot(restored))
            suite[case + "-" + fmt] = case_data(graph, native)
            strict(viewer, restored)
            extra = list(differences(control, returned))
            changes = list(differences(source, returned))
            anchors = []
            for key in values + defs:
                attr = inst.ATTR if key in values else inst.DEF
                for item in (source, returned):
                    assert attr in item[key]
                anchors.append(math.dist(source[key][b.PLACEMENT]["origin"],
                                         returned[key][b.PLACEMENT]["origin"]))
                if "mText" in source[key][attr]:
                    anchors.append(math.dist(source[key][attr]["mText"]["placement"]["origin"],
                                             returned[key][attr]["mText"]["placement"]["origin"]))
            output[f"{case}-{fmt}"] = {
                "values": len(values), "definitions": len(defs), "anchors": len(anchors),
                "maxAnchorError": max(anchors), "differences": changes, "vsControl": extra}
            print(case, fmt, "max position delta", max(anchors), "control differences", len(extra))
            print(Counter(p.split("/ifccad::")[-1] for p, _, _ in changes))
            assert not extra, extra[:2]
            assert max(anchors) < 1e-10
            # Freeze a bounded loss inventory. Any new mismatch must be investigated.
            losses = Counter(p.split("/ifccad::")[-1] for p, _, _ in changes)
            expected = ({"blockAttribute/definition": 12, "blockAttribute/mText/layer": 6,
                         "blockAttribute/text/content/0/text": 6} if case == "scales" else
                        {"blockAttribute/definition": 32, "blockAttribute/fields/records/1/format": 8,
                         "blockAttribute/text/content/0/text": 4, "blockAttribute/text/content": 4,
                         "attributeDefinition/fields/records/1/format": 2,
                         "attributeDefinition/text/content/0/text": 1,
                         "attributeDefinition/text/content": 1})
            assert losses == expected, losses
            for key, before, after in changes:
                if key.endswith("/mText/layer"):
                    assert (before, after) == ("Samples", "0")
                if key.endswith("/definition"):
                    assert before and after is None
                if "/text/content" in key:
                    owner = key.split("/ifccad::")[0].removeprefix("/")
                    assert "mText" in (source[owner].get(inst.ATTR) or source[owner][inst.DEF])
    return output


def case_data(graph, native):
    nodes = b.index(native)
    expected = {}
    for p, n in nodes.items():
        ref = n["attributes"].get(b.INSTANCE)
        if not ref:
            continue
        block = nodes[ref["definition"]]
        geometry = [b.alias(block["children"][k]) for k in sorted(block["children"], key=int)]
        values = []
        for k in sorted(n.get("children", {}), key=int):
            target = n["children"][k]
            attrs = nodes[target]["attributes"]
            payload = attrs[inst.ATTR]
            row = dict(id=b.alias(target), tag=payload["tag"], placement=attrs[b.PLACEMENT],
                       embedded=payload.get("mText", {}).get("placement"))
            if payload.get("definition"):
                row["definition"] = b.alias(payload["definition"])
            values.append(row)
        expected[b.alias(p)] = dict(geometry=geometry, values=values)
    return dict(graph=graph, expected=expected)


def strict(viewer, native):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "returned.ifcx"
        b.write(path, native)
        b.verify_native(viewer, path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--viewer", type=Path, required=True)
    parser.add_argument("--ifc5", required=True)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--direct", action="store_true", help="Check direct ATTDEF overrides")
    args = parser.parse_args()
    if args.direct:
        import direct as adapter
    else:
        adapter = inst
    b.require(__debug__, "Run without -O")
    suite = {}
    for name in ("attributes", "scales"):
        src = b.read(args.folder / name / "source.ifcx")
        graph = b.read(args.folder / name / "instance.ifcx")
        inst.equivalent(inst.snapshot(src), inst.snapshot(adapter.restore(graph)))
        suite[name] = case_data(graph, src)

    # Move only the parent in the most demanding case. Independently predict
    # every changed native anchor, including the two different NOTE origins.
    moved = copy.deepcopy(suite["scales"]["graph"])
    native = b.read(args.folder / "scales" / "source.ifcx")
    nodes = b.index(native)
    insert = nodes["/cad/d1/e78"]
    points = [b.index(moved)["d1_e78"]["attributes"][b.USD_OP]["transform"][3],
              insert["attributes"][b.INSTANCE]["transform"]["placement"]["origin"]]
    for child in insert["children"].values():
        attrs = nodes[child]["attributes"]
        points.append(attrs[b.PLACEMENT]["origin"])
        if "mText" in attrs[inst.ATTR]:
            points.append(attrs[inst.ATTR]["mText"]["placement"]["origin"])
    for p in points:
        p[0] += 5
        p[1] -= 3
    result = adapter.restore(moved)
    inst.equivalent(inst.snapshot(native), inst.snapshot(result))
    strict(args.viewer, result)
    suite["moved"] = case_data(moved, native)
    # A stretch of a local frame cannot become a native orthonormal Text
    # placement. A duplicate order must not silently overwrite another value.
    for mode in ("stretch", "order"):
        bad = copy.deepcopy(moved)
        branch = "Body" if args.direct else "Attributes"
        slot = b.index(bad)[f"d1_e78/{branch}/d1_e172"]["attributes"]
        if mode == "stretch":
            slot[b.USD_OP]["transform"][0][0] *= 2
        else:
            slot[inst.ORDER] = 1
        try:
            adapter.restore(bad)
        except ValueError as exc:
            assert ("text frame" if mode == "stretch" else "Duplicate attribute") in str(exc)
        else:
            raise AssertionError(f"Unexpected acceptance of {mode}")

    for name in ["markers", "house", "entities", "hello-paper-layouts", "hello-nested-blocks"]:
        base = check.FIXTURES if name.startswith("hello-") else check.SAMPLES
        file = check.markers() if name == "markers" else b.read(base / (name + ".ifcx"))
        graph = adapter.project(file)
        inst.equivalent(inst.snapshot(file), inst.snapshot(adapter.restore(graph)))
        suite[name] = case_data(graph, file)
        if args.direct:
            strict(args.viewer, adapter.restore(graph))

    if args.direct:
        # The definition has MText. A plain ATTRIB must mask the inherited
        # default only in F, and retain the binding after a tag change.
        plain = b.read(args.folder / "scales" / "source.ifcx")
        value = b.index(plain)["/cad/d1/e80"]["attributes"][inst.ATTR]
        del value["mText"]
        value["tag"] = "Renamed"
        graph = adapter.project(plain)
        assert b.index(graph)["d1_e78/Body/d1_e173"]["children"] == {"MText": None}
        graph["data"].reverse()
        body = b.index(graph)["geometry_prototype_d1_block_1"]
        body["children"] = dict(reversed(body["children"].items()))
        restored = adapter.restore(graph)
        inst.equivalent(inst.snapshot(plain), inst.snapshot(restored))
        strict(args.viewer, restored)
        suite["plain"] = case_data(graph, plain)
        for mode in ("bad-axis", "wrong-target", "duplicate-index"):
            bad = copy.deepcopy(graph)
            entries = b.index(bad)
            definition = entries["d1_e172"]["attributes"]
            if mode == "bad-axis":
                definition[b.USD_OP]["transform"][2][2] = 2
            elif mode == "wrong-target":
                entries["d1_e78/Body/d1_e172"]["path"] = "d1_e78/Body/d1_e171"
            else:
                definition[adapter.INDEX] = 0
            try:
                adapter.restore(bad)
            except ValueError:
                continue
            raise AssertionError(f"Unexpected acceptance of {mode}")

    report = compare(args.folder, suite, args.viewer, adapter)
    check.compose(args.ifc5, suite, "compose_instance.ts")
    if args.report:
        b.write(args.report, report)


if __name__ == "__main__":
    main()

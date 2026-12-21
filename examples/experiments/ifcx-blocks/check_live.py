"""Strict variant D checks. Write the physical samples once and inspect separately."""

import argparse
import copy
import hashlib
import math
from pathlib import Path

import blocks as b
import check
import check_exchange as cad
import exchange
import instance as inst
import live

BLOCK = "d1_block_1"
CODE = "d1_e172"
NOTE = "d1_e173"
H = live.HEIGHT
OP = live.OP
EX = b.EX


def path(j, tag=CODE):
    return f"d1_e{63 + 3*j}/Body/{tag}"


def a(graph, name):
    return b.index(graph)[name]["attributes"]


def gallery():
    """Author known intentions. Never infer them from matching CAD numbers."""
    g = live.project(exchange.gallery())
    a(g, CODE)[H] = 2.5
    for j in range(6):
        # A follows the entire definition. B-F keep their independent CAD
        # anchors. F also keeps its own alignment, rotation and width.
        keep = {OP} if j else set()
        if j == 5:
            keep.update(EX+k for k in ("effects", "widthFactor", "horizontal", "lockPosition"))
        live.reset(g, path(j), live.keys(False) - keep)
        live.reset(g, path(j, NOTE), live.keys(False) - {OP})
        live.reset(g, path(j, NOTE)+"/MText", live.keys(True) - {OP, EX+"wrapWidth"})
    a(g, path(1))[H] = 2.5  # intentionally equal
    a(g, path(2))[H] = 4.0
    a(g, path(5))[H] = 4.0
    a(g, path(5, NOTE)+"/MText")[H] = 2.0
    return g


def stages():
    before = gallery()
    edited = copy.deepcopy(before)
    live.reset(edited, path(2), [H])
    a(edited, CODE)[H] = 3.5
    a(edited, "default_"+NOTE)[H] = 1.75
    synced = live.sync(edited, BLOCK, keep_multiline_frames=True)
    return {"before": before, "edited": edited, "synced": synced}


def expected(stage):
    if stage == "before":
        return [2.5, 2.5, 4, 2.5, 2.5, 4], [1.5]*5 + [2]
    if stage == "edited":
        return [3.5, 2.5, 3.5, 3.5, 3.5, 4], [1.75]*5 + [2]
    return [3.5]*6, [1.75]*6


def verify_native(stage, file):
    """Independently predict anchors and both signed text basis vectors."""
    heights, notes = expected(stage)
    nodes = b.index(file)
    for j, (label, caption, sx, sy, degrees) in enumerate(exchange.CASES):
        x, y = 30 + (j % 3)*60, 85 - (j // 3)*54
        code, note = [nodes[f"/cad/d1/e{64+j*3+k}"]["attributes"] for k in range(2)]
        text = code[inst.ATTR]["text"]
        assert text["content"][0]["text"] == label+"-01"
        mt = note[inst.ATTR]["mText"]
        assert mt["text"]["content"][0]["inlines"][0]["text"] == caption
        check.close([mt["text"]["height"]], [notes[j]])
        check.close(mt["placement"]["origin"], [x-12, y-15, 0])
        check.close(note[b.PLACEMENT]["origin"], [x-11, y-14, 0])
        if stage == "synced" or j == 0:
            t = math.radians(degrees)
            c, s = math.cos(t), math.sin(t)
            check.close(code[b.PLACEMENT]["origin"],
                        [x+2*sx*c-2*sy*s, y+2*sx*s+2*sy*c, 0])
            r = text.get("rotation", 0)
            h = text["layout"]["height"]
            w = h * text["layout"]["widthFactor"]
            w *= -1 if text.get("backward") else 1
            h *= -1 if text.get("upsideDown") else 1
            check.close([w*math.cos(r), w*math.sin(r), -h*math.sin(r), h*math.cos(r)],
                        [heights[j]*v for v in (sx*c, sx*s, -sy*s, sy*c)])
        else:
            check.close(code[b.PLACEMENT]["origin"], [x, y+20, 0])
            assert text["layout"]["height"] == heights[j]


def write_samples(folder, viewer):
    folder.mkdir()
    for stage, graph in stages().items():
        target = folder / stage
        target.mkdir()
        b.write(target/"live.ifcx", graph)
        native = live.restore(b.read(target/"live.ifcx"))
        verify_native(stage, native)
        source = target/"materialized.ifcx"
        b.write(source, native)
        b.verify_native(viewer, source)
        for fmt in ("dwg", "dxf"):
            exchange.exchange(viewer, source, target, fmt)


def snapshot(file):
    return {k:v for k,v in cad.records(file).items() if inst.ATTR in v}


def inspect_return(target, fmt, viewer, suite, adapter=live):
    source = b.read(target/"materialized.ifcx")
    diag = b.read(target/(fmt+"-diagnostics.json"))
    assert hashlib.sha256((target/("drawing."+fmt)).read_bytes()).hexdigest() == diag["sha256"]
    assert diag["check"]["expected"] == diag["check"]["actual"]
    native = b.read(target/(fmt+".ifcx"))
    graph = adapter.project(native)
    result = adapter.restore(graph)
    inst.equivalent(inst.snapshot(native), inst.snapshot(result))
    cad.strict(viewer, result)
    before, after = cad.records(source), cad.records(native)
    assert before.keys() == after.keys()
    changes = list(cad.differences(before, after))
    lost = [p for p,x,y in changes if p.endswith("/definition") and x and y is None]
    assert len(lost) == 12
    for p,x,y in changes:
        if p in lost:
            continue
        assert p.endswith("/ifccad::blockAttribute/text/content/0/text") and x.startswith("Fallback "), (p,x,y)
    assert len(changes) == 18
    attrs = snapshot(native)
    assert len(attrs) == 12
    differences = []
    code = []
    for key, v in attrs.items():
        differences.append(math.dist(v[b.PLACEMENT]["origin"], before[key][b.PLACEMENT]["origin"]))
        val = v[inst.ATTR]
        if "mText" in val:
            differences.append(math.dist(val["mText"]["placement"]["origin"],
                                         before[key][inst.ATTR]["mText"]["placement"]["origin"]))
        else:
            code.append(val["text"]["layout"]["height"])
    assert len(differences) == 18 and max(differences) < 1e-10
    assert not list(live.bound(b.index(graph)))
    # An edit after reopening must actually change the definition, while
    # every unbound concrete value stays put, even if its old height matched.
    changed = copy.deepcopy(graph)
    definition, = [n for n in changed["data"] if live.DEF in n.get("attributes", {})
                   and n["attributes"][EX+"tag"] == "CODE"]
    definition["attributes"][H] = 6.
    new_native = adapter.restore(changed)
    assert [v[inst.DEF]["text"]["layout"]["height"] for v in cad.records(new_native).values()
            if isinstance(v, dict) and inst.DEF in v and v[inst.DEF]["tag"] == "CODE"] == [6.]
    after_edit = snapshot(new_native)
    assert not list(cad.differences(attrs, after_edit))
    rechecked = [v[inst.ATTR]["text"]["layout"]["height"] for v in after_edit.values()
                 if v[inst.ATTR]["tag"] == "CODE"]
    assert rechecked == code
    block, = [n["path"] for n in graph["data"] if b.BLOCK in n.get("attributes", {})]
    assert live.sync(changed, block) == changed
    cad.strict(viewer, new_native)
    suite[target.name+"-"+fmt] = dict(graph=changed, heights=code, detached=True)
    return dict(concrete=len(attrs), lostBindings=len(lost), maxAnchorError=max(differences),
                codeHeights=code, afterDefinitionHeight6=rechecked, differences=changes)


def check_edits(suite, viewer):
    g = stages()["edited"]
    # Preserve pinned properties even when the effective values coincide.
    assert H not in a(g, path(0)) and a(g, path(1))[H] == 2.5 and H not in a(g, path(2))
    t = live.sync(g, BLOCK, [H])
    assert H not in a(t, path(5)) and a(g, path(5))[H] == 4
    assert a(t, path(5))[OP] == a(g, path(5))[OP]
    assert live.sync(t, BLOCK, [H]) == t
    for prop in (live.VALUE, inst.ID, inst.ORDER):
        try:
            live.reset(t, path(5), [prop])
        except ValueError:
            continue
        raise AssertionError("Reset removed a protected property")
    full = live.sync(g, BLOCK)
    assert all(not (keys & n["attributes"].keys()) for n, _, _, m in live.links(b.index(full))
               for keys in [live.keys(m)])
    suite["full"] = dict(graph=copy.deepcopy(full), heights=expected("synced")[0], notes=expected("synced")[1])
    try:
        live.restore(full)
    except ValueError as exc:
        assert "MText" in str(exc)
    else:
        raise AssertionError("Lossy multiline conversion")
    # Full ATTSYNC on a rigid gallery remains expressible, including MText.
    for j in range(6):
        n = a(full, "d1_e"+str(63+3*j))
        n[OP] = b.matrix({"origin": n[OP]["transform"][3][:3],
                          "xAxis":[1.,0.,0.], "yAxis":[0.,1.,0.]})
        n.pop(b.FACTORS, None)
    rigid = live.restore(full)
    cad.strict(viewer, rigid)
    for v in snapshot(rigid).values():
        if "mText" in v[inst.ATTR]:
            assert v[inst.ATTR]["mText"]["text"]["height"] == 1.75
            check.close(v[b.PLACEMENT]["origin"], v[inst.ATTR]["mText"]["placement"]["origin"])
    for filename in ("attributes.ifcx", "entities.ifcx"):
        native = b.read(check.SAMPLES/filename)
        graph = live.project(native)
        restored = live.restore(graph)
        inst.equivalent(inst.snapshot(native), inst.snapshot(restored))
        cad.strict(viewer, restored)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--viewer", required=True, type=Path)
    parser.add_argument("--ifc5", help="Check previously written samples with pinned IFCX source")
    args = parser.parse_args()
    b.require(__debug__, "Run without -O")
    if not args.ifc5:
        write_samples(args.folder, args.viewer)
        return
    suite, report = {}, {}
    check_edits(suite, args.viewer)
    for stage, graph in stages().items():
        target = args.folder / stage
        assert b.read(target/"live.ifcx") == graph
        native = b.read(target/"materialized.ifcx")
        inst.equivalent(inst.snapshot(native), inst.snapshot(live.restore(graph)))
        verify_native(stage, native)
        heights, notes = expected(stage)
        suite[stage] = dict(graph=graph, heights=heights, notes=notes)
        report[stage] = dict(localHeights=heights, noteHeights=notes)
        for fmt in ("dwg", "dxf"):
            report[stage][fmt] = inspect_return(target, fmt, args.viewer, suite)
    # Same second edit as on the reimported snapshots, this time retaining
    # native D intent. B and F alone have an explicit height.
    changed = copy.deepcopy(suite["edited"]["graph"])
    a(changed, CODE)[H] = 6.
    new_native = live.restore(changed)
    cad.strict(args.viewer, new_native)
    heights = [v[inst.ATTR]["text"]["layout"]["height"] for v in snapshot(new_native).values()
               if v[inst.ATTR]["tag"] == "CODE"]
    assert heights == [6., 2.5, 6., 6., 6., 4.]
    report["edited"]["liveAfterDefinitionHeight6"] = heights
    suite["live6"] = dict(graph=changed, heights=heights, notes=expected("edited")[1])
    check.compose(args.ifc5, suite, "compose_live.ts")
    b.write(args.folder/"comparison.json", report)


if __name__ == "__main__":
    main()

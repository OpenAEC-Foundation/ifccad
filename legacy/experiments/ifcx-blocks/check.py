"""Reproduce the two review graphs and run the bounded architecture checks."""

import argparse
import copy
import hashlib
import json
import math
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import blocks as b

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SAMPLES = ROOT / "examples/ifccad"
FIXTURES = ROOT / "tests/fixtures/ifccad"
PIN = "1a63082ada967c683cfacee2005f8f749c8e1b79"
MODULES = ("util/mm", "composition/path", "composition/node", "composition/cycles",
           "composition/compose", "schema/schema-validation", "workflows")


def markers():
    """Keep the original entity IDs and the catalogue's two annotation contexts."""
    file = b.read(SAMPLES / "entities.ifcx")
    file["header"]["id"] = "catalogue-markers-block-inheritance"
    nodes = b.index(file)
    root = nodes["/cad/d1"]
    keep = {"annotationScale1", "annotationScale2", "block1", "model",
            "layer0", "layer1", "linePattern0", "textStyle0", "modelWindow1"}
    root["children"] = {k: v for k, v in root["children"].items() if k in keep}
    model = nodes[root["children"]["model"]]
    model["children"] = {str(i): f"/cad/d1/e{63 + i * 3}" for i in range(3)}
    window = nodes[root["children"]["modelWindow1"]]["attributes"]["ifccad::modelWindow"]
    window["view"].update(center=[146, 553], height=70)
    file["data"] = []

    def include(path):
        file["data"].append(nodes[path])
        for child in nodes[path].get("children", {}).values():
            include(child)

    include(root["path"])
    return file


def point(node, xyz):
    m = node["attributes"][b.USD_OP]["transform"]
    return [sum(x * row[i] for x, row in zip([*xyz, 1], m)) for i in range(3)]


def close(actual, expected):
    b.require(len(actual) == len(expected) and all(
        math.isclose(x, y, rel_tol=0, abs_tol=1e-12) for x, y in zip(actual, expected)),
        f"{actual} != {expected}")


def rejected(graph):
    try:
        b.restore(graph)
    except (ValueError, KeyError):
        return
    raise AssertionError("Unexpected acceptance of inconsistent graph")


def placements(graphs):
    nodes = b.index(graphs["markers"])
    for i, x, end in [(63, 107, [127, 547, 0]), (66, 138, [146, 565, 0]),
                      (69, 169, [165, 547, 0])]:
        ins = nodes[f"d1_e{i}"]
        body = nodes[ins["children"]["body"]]
        close(point(body, [12, 0, 0]), end)
        a, note = [nodes[ins["children"][k]]["attributes"] for k in ("0", "1")]
        close(a[b.PLACEMENT]["origin"], [x, 568, 0])
        close(note["ifccad::blockAttribute"]["mText"]["placement"]["origin"], [x, 542, 0])
        assert a["ifccad::blockAttribute"]["definition"] == "d1_e172"

    # A nested text is already placed in the outer definition. Only its outer
    # occurrence moves it. The constant ATTDEF instead belongs to the prototype.
    at = b.index(graphs["attributes"])
    assert at["d1_e46"]["attributes"]["ifccad::attributeDefinition"]["flags"]["constant"]
    assert at["d1_e53"]["children"]["0"] == "d1_e54"
    text = at["d1_e54"]["attributes"][b.PLACEMENT]["origin"]
    close(point(at["body_d1_e24"], text), [text[0] + 270, *text[1:]])
    ref = at["body_d1_e10"]
    close(point(ref, point(at["content_d1_block_1"], [8, 11, 0])),
          [130 - 1.2*math.cos(.15) - 2.2*math.sin(.15),
           -1.2*math.sin(.15) + 2.2*math.cos(.15), 0])

    nested = b.index(graphs["nested"])
    for i, origin in [(3, 20), (5, 40)]:
        for x in (2, 4):
            q = point(nested["content_d1_block_1"], [x, 0, 0])
            q = point(nested["body_d1_e7"], q)
            close(point(nested[f"body_d1_e{i}"], q),
                  [origin + (x + 3)*2*math.cos(.25), (x + 3)*2*math.sin(.25), 0])

    paper = b.index(graphs["paper"])
    close(point(paper["body_d1_e7"], [5, 0, 0]), [70, 20, 0])
    assert sum(b.USD_OP in n["attributes"] for n in graphs["entities-primitives"]["data"]
               if "attributes" in n and "ifccad::entity" in n["attributes"]) == 47

    # Distinguish the two stages at the binary64 cancellation boundary.
    base = 2**54
    offset = {"origin": [-base, 0, 0], "xAxis": [1, 0, 0], "yAxis": [0, 1, 0]}
    outer = dict(offset, origin=[1.0, 0, 0])
    shift = {"attributes": {b.USD_OP: b.matrix(offset)}}
    body = {"attributes": {b.USD_OP: b.matrix(outer)}}
    close(point(body, point(shift, [float(base), 0, 0])), [1, 0, 0])
    assert float(base) + (1.0 - base) == 0
    tilted = dict(outer, yAxis=[0, 0, 1])
    close(point({"attributes": {b.USD_OP: b.matrix(tilted, math.pi/2, [-2, 3, 4])}},
                [1, 2, 3]), [-5, -12, -2])

    for change in ("override", "factors", "wrongTarget", "extraPlacement"):
        bad = copy.deepcopy(graphs["markers"])
        n = b.index(bad)
        body = n["body_d1_e66"]
        if change == "override":
            body["children"] = {"0": "d1_e67"}
        if change == "factors":
            body["attributes"][b.USD_OP]["transform"][0][0] = 9
        if change == "wrongTarget":
            body["inherits"]["block"] = "d1_e64"
        if change == "extraPlacement":
            n["d1_e66"]["attributes"][b.USD_OP] = body["attributes"][b.USD_OP]
        rejected(bad)


def edited_markers(source):
    graph = copy.deepcopy(source)
    nodes = b.index(graph)
    nodes["d1_e171"]["attributes"]["ifccad::geom::circle"]["radius"] = 2.0
    code = nodes["d1_e67"]["attributes"]["ifccad::blockAttribute"]
    code["text"]["content"][0]["text"] = "M-02B"
    # This is an independent text edit, not a resynchronization from ATTDEF.
    nodes["d1_e67"]["attributes"][b.PLACEMENT]["origin"][1] += 3
    return graph


def compose(repo, graphs, driver="compose.ts"):
    if repo == "-":
        src = sys.stdin.read()
    else:
        parts = []
        for name in MODULES:
            source = subprocess.check_output(
                ["git", "-C", repo, "show", f"{PIN}:src/ifcx-core/{name}.ts"], encoding="utf-8")
            parts.append(re.sub(r"^import.*$", "", source, flags=re.MULTILINE))
        src = "\n".join(parts)
    digest = hashlib.sha256(src.strip().encode()).hexdigest()
    b.require(digest == "55bee3de2470bd45ac6243da3f1d4ee21e4f12a11378fcd7895c35ae01e8e242",
              f"Unexpected upstream code {digest}")
    with tempfile.TemporaryDirectory() as tmp:
        runner = Path(tmp) / "compose.mts"
        runner.write_text(src + "\n" + (HERE / driver).read_text(encoding="utf-8"),
                          encoding="utf-8")
        subprocess.run(["node", str(runner)], input=json.dumps(graphs), text=True, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--viewer", required=True, type=Path)
    parser.add_argument("--ifc5", required=True, help="IFC5-development checkout containing the pin")
    parser.add_argument("--write-examples", action="store_true", help="Create missing examples only")
    args = parser.parse_args()
    b.require(__debug__, "Run without -O")
    cases = {"markers": markers(), "nested": b.read(FIXTURES / "hello-nested-blocks.ifcx"),
             "paper": b.read(FIXTURES / "hello-paper-layouts.ifcx")}
    cases.update({k: b.read(SAMPLES / f"{k}.ifcx") for k in ("attributes", "entities", "house")})
    graphs = {}
    with tempfile.TemporaryDirectory() as tmp:
        for name, native in cases.items():
            source = Path(tmp) / f"{name}.ifcx"
            b.write(source, native)
            b.verify_native(args.viewer, source)
            for primitives in (False, True):
                label = name + ("-primitives" if primitives else "")
                graph = b.project(native, primitives)
                assert "/cad/" not in json.dumps(graph)
                output = Path(tmp) / f"{label}-experiment.ifcx"
                b.write(output, graph)
                graphs[label] = b.read(output)
                restored = b.restore(graphs[label])
                assert restored == b.normalized(native), label
                back = Path(tmp) / f"{label}-restored.ifcx"
                b.write(back, restored)
                b.verify_native(args.viewer, back)
        edited = edited_markers(graphs["markers"])
        back = Path(tmp) / "edited.ifcx"
        b.write(back, b.restore(edited))
        b.verify_native(args.viewer, back)
        assert b.project(b.read(back)) == edited
        graphs["markers-edited"] = edited
    placements(graphs)
    compose(args.ifc5, graphs)
    for name in ("markers", "nested"):
        example = HERE / f"{name}.ifcx"
        if args.write_examples and not example.exists():
            b.write(example, graphs[name])
        assert b.read(example) == graphs[name], name
    print("PASS: native sources and 12 restores, upstream composition, placement and rejection checks")


if __name__ == "__main__":
    main()

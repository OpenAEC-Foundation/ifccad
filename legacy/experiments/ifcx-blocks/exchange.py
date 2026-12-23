"""Write actual AC1032 files and read each file in a new viewer CLI process."""

import argparse
import base64
import copy
import hashlib
import json
import math
from pathlib import Path
import subprocess

import blocks as b
import check
import instance as inst

CASES = [
    ("A", "Identity", 1, 1, 0),
    ("B", "Mirror X", -1, 1, 0),
    ("C", "Mirror Y", 1, -1, 0),
    ("D", "Unequal XY", 1.8, .65, 0),
    ("E", "Rotate + XY", 1.8, .65, 32),
    ("F", "Mirror + rotate + XY", -1.8, .65, 32),
]


def gallery():
    file = check.markers()
    file["header"]["id"] = "insert-local-attributes"
    nodes = b.index(file)
    prefix = "/cad/d1/"
    nodes[prefix + "block/1"]["attributes"][b.BLOCK].pop("annotation")
    layout = nodes[prefix + "layout/1"]
    layout["children"] = {}
    view = nodes[prefix + "modelWindow/1"]["attributes"]["ifccad::modelWindow"]["view"]
    view.update(center=[90, 60], height=137)
    template = [nodes[prefix + "e" + str(k)] for k in (63, 64, 65)]
    file["data"] = [node for p, node in nodes.items()
                    if p not in {prefix + f"e{k}" for k in range(63, 72)}]
    for j, (label, caption, sx, sy, degrees) in enumerate(CASES):
        x, y = 30 + (j % 3)*60, 85 - (j // 3)*54
        insert, code, note = copy.deepcopy(template)
        for k, node in enumerate((insert, code, note)):
            node["path"] = prefix + f"e{63 + j*3 + k}"
            file["data"].append(node)
        layout["children"][str(j)] = insert["path"]
        insert["children"] = {"0": code["path"], "1": note["path"]}
        a = insert["attributes"]
        del a[b.ANNOTATION]  # isolate the base frame, contexts tested in attributes.ifcx
        t = a[b.INSTANCE]["transform"]
        t["placement"]["origin"] = [x, y, 0]
        t.update(rotation=math.radians(degrees), scale=[sx, sy, 1.0])
        code["attributes"][b.PLACEMENT]["origin"] = [x, y + 20, 0]
        value = code["attributes"][inst.ATTR]
        value["text"]["content"][0]["text"] = f"{label}-01"
        value["text"]["layout"].update(height=2.8, horizontal="center", widthFactor=.9)
        value["text"]["rotation"] = .12 if j >= 3 else 0
        value["text"]["backward"] = j == 1
        value["text"]["upsideDown"] = j == 2
        value["lockPosition"] = j == 5
        # The outer fallback and embedded text deliberately have different anchors.
        note["attributes"][b.PLACEMENT]["origin"] = [x - 11, y - 14, 0]
        note = note["attributes"][inst.ATTR]
        note["text"]["content"][0]["text"] = "Fallback " + label
        mt = note["mText"]
        mt["placement"]["origin"] = [x - 12, y - 15, 0]
        mt["text"].update(height=2.0, wrapWidth=42)
        for paragraph, text in zip(mt["text"]["content"], (caption, f"X {sx} / Y {sy}"), strict=True):
            paragraph["inlines"][0]["text"] = text
    return file


def cli(viewer, *args):
    p = subprocess.run([viewer, *args], capture_output=True, check=True, timeout=60)
    result, = [v["result"] for line in p.stdout.splitlines()
               if (v := json.loads(line)).get("type") == "result"]
    b.require(result["failure"] is None, f"{args}: {result['failure']}")
    b.require(result["validation"]["status"] == "valid" and result["validation"]["strictAvailable"],
              f"Failed validation {args}")
    b.require(result["conversion"]["backend"] == "opencaddocument", "Unexpected backend")
    return result


def download(result, path):
    data = result["export"]["download"]
    raw = base64.b64decode(data["base64"], validate=True)
    b.require(len(raw) == data["byteLength"], "Bad download length")
    with path.open("xb") as out:
        out.write(raw)
    return raw


def exchange(viewer, native, target, suffix):
    cad = target / ("drawing." + suffix)
    writer = cli(viewer, "export-drawing", native, suffix, "AC1032")
    check_data = writer["export"]["fileCheck"]
    b.require(check_data["version"] == "AC1032" and all(check_data[k] for k in
              ("cadReadback", "strictNativeReadback", "versionMatched")), "Bad CAD readback")
    raw = download(writer, cad)
    b.require(raw.startswith(b"AC1032") if suffix == "dwg" else b"AC1032" in raw, "Bad signature")
    reader = cli(viewer, "cad", cad)
    back = target / (suffix + ".ifcx")
    download(reader, back)
    b.verify_native(viewer, back)
    b.write(target / (suffix + "-diagnostics.json"), {
        "sha256": hashlib.sha256(raw).hexdigest(),
        "check": check_data, "export": writer["conversion"]["diagnostics"],
        "import": reader["conversion"]["diagnostics"]})
    print(target.parent.name, target.name, suffix, len(raw), "bytes strictly read", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--viewer", required=True, type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--direct", action="store_true", help="Use direct ATTDEF overrides")
    args = parser.parse_args()
    if args.direct:
        import direct as adapter
    else:
        adapter = inst
    args.output.mkdir()
    for case, source in [("scales", gallery()), ("attributes", b.read(check.SAMPLES / "attributes.ifcx"))]:
        root = args.output / case
        root.mkdir()
        original = root / "source.ifcx"
        b.write(original, source)
        b.verify_native(args.viewer, original)
        graph_path = root / "instance.ifcx"
        b.write(graph_path, adapter.project(source))
        restored = adapter.restore(b.read(graph_path))
        inst.equivalent(inst.snapshot(source), inst.snapshot(restored))
        restored_path = root / "restored.ifcx"
        b.write(restored_path, restored)
        b.verify_native(args.viewer, restored_path)
        for route, native in [("instance", restored_path), ("control", original)]:
            target = root / route
            target.mkdir()
            for suffix in ("dwg", "dxf"):
                exchange(args.viewer, native, target, suffix)


if __name__ == "__main__":
    main()

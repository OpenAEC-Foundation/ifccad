// Appended to the pinned, import-free IFC5 sources by check.py.
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const input = JSON.parse(readFileSync(0, "utf8"));
for (const [label, file] of Object.entries(input)) {
    const nodes = new Map(file.data.map(n => [n.path, n]));
    const root = LoadIfcxFile(file, false);
    assert.deepEqual([...root.children.keys()], ["d1"], label);
    // Upstream LoadIfcxFile does not resolve imports. Check the three local
    // attribute declarations separately, without pretending to import USD.
    const local = file.data.map(n => ({
        path: n.path,
        attributes: Object.fromEntries(Object.entries(n.attributes || {})
            .filter(([k]) => k.startsWith("ifccad::experiment::")))
    }));
    Validate(file.schemas, FlattenCompositionInput(ToInputNodes(local)));

    let inserts = 0, attributes = 0;
    function walk(node, id) {
        const source = nodes.get(id);
        const attrs = source.attributes ?? {};
        assert.equal(node.node, id);
        assert.deepEqual(Object.fromEntries(node.attributes), attrs);
        let children = source.children ?? {};
        if (source.inherits) {
            assert(!source.children);
            children = nodes.get(source.inherits.block).children;
            assert(!node.attributes.has("ifccad::blockDefinition"));
            assert(node.attributes.has("usd::xformop"));
            inserts++;
        }
        if (attrs["ifccad::experiment::insert"]) {
            assert(!node.attributes.has("usd::xformop"));
            assert(node.children.has("body"));
            assert(!node.attributes.has("ifccad::blockInstance"));
            for (const [key, value] of node.children) {
                if (key !== "body") {
                    assert(value.attributes.has("ifccad::blockAttribute"));
                    attributes++;
                }
            }
        }
        assert.deepEqual([...node.children.keys()].sort(), Object.keys(children).sort());
        for (const [key, target] of Object.entries(children)) {
            walk(node.children.get(key), target);
        }
    }
    walk(root.children.get("d1"), "d1");
    assert(inserts > 0);
    if (label === "markers" || label === "markers-edited") {
        assert.equal(inserts, 3);
        assert.equal(attributes, 6);
        const model = root.children.get("d1").children.get("model");
        const edited = label === "markers-edited";
        for (const [k, insert] of model.children) {
            const body = insert.children.get("body");
            assert.equal(body.children.get("1").attributes.get("ifccad::geom::circle").radius,
                edited ? 2 : 1.5);
            const code = insert.children.get("0").attributes;
            const target = edited && k === "1";
            assert.equal(code.get("ifccad::blockAttribute").text.content[0].text,
                target ? "M-02B" : "M-0" + (Number(k) + 1));
            assert.equal(code.get("ifccad::geom::placement").origin[1], target ? 571 : 568);
            assert.deepEqual([...body.children.values()].map(n => n.node),
                ["d1_e170", "d1_e171", "d1_e172", "d1_e173"]);
        }
    }
    console.log(label, "one root,", inserts, "expanded bodies,", attributes, "ATTRIBs");
}

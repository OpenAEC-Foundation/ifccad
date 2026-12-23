// Appended to the pinned, digest-checked buildingSMART modules by check.compose.
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const ex = "ifccad::experiment::";
const draw = ex + "drawOrder";
const block = "ifccad::blockDefinition";
const uuid8 = /^[0-9a-f]{8}-[0-9a-f]{4}-8[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;

// Extra CAD rules. The generic composer does not know which keys must be ordered.
function validateCad(pre, root) {
    for (const [path, raw] of pre) {
        const owner = GetHead(path);
        assert.match(owner, uuid8);
        if (owner !== path) {
            assert(pre.get(owner)?.inherits.block, "unknown override owner");
            const insert = ComposeNodeFromPath(owner, pre);
            assert(GetChildNodeWithPath(insert, GetTail(path)), "dangling override");
        }
        if (raw.inherits.block) {
            assert(pre.get(raw.inherits.block)?.attributes[block], "invalid block target");
            assert(!raw.attributes[block]);
        }
        for (const [key, value] of Object.entries(raw.children)) {
            if (value === null) continue;
            assert.match(value, uuid8);
            if (key !== "MText" && key !== "model") assert.equal(key, value, "wrong child key");
        }
    }

    const visits = new Map();
    function visit(node) {
        const attrs = node.attributes;
        const order = attrs.get(draw);
        if (attrs.has(block) || attrs.has("ifccad::layout")) {
            assert(Array.isArray(order), "missing drawOrder");
            // Detached ATTRIBs follow their own CAD order, outside the block list.
            const keys = [...node.children].filter(([, child]) =>
                !child.attributes.has(ex + "value") || child.attributes.has(ex + "definition")
            ).map(([key]) => key);
            assert.deepEqual([...order].sort(), keys.sort(), "invalid drawOrder");
        }
        if (pre.get(node.node).inherits.block) {
            assert(!attrs.has(ex + "insert") && !node.children.has("Body"));
            assert(attrs.has(block) && attrs.has("usd::xformop"));
            visits.set(node.node, 1 + (visits.get(node.node) || 0));
        }
        node.children.forEach(visit);
    }
    assert.equal(root.children.size, 1);
    root.children.forEach(visit);
    return visits;
}

function runCase({graph, ids, layers = [], heights, notes, expected, reject, nested, end = 2, detached}) {
    // Layer arrays are concatenated weak to strong, as authored data.
    const data = [...graph.data, ...layers.flat()];
    const local = data.map(n => ({
        path: n.path,
        attributes: Object.fromEntries(Object.entries(n.attributes || {}).filter(([k]) => k.startsWith(ex)))
    }));
    Validate(graph.schemas, FlattenCompositionInput(ToInputNodes(local)));
    const pre = FlattenCompositionInput(ToInputNodes(data));
    const root = LoadIfcxFile({...graph, data}, false);
    if (reject) {
        assert.throws(() => validateCad(pre, root), new RegExp(reject));
        return;
    }
    const visits = validateCad(pre, root);
    const drawing = root.children.get(ids.d1);
    const model = drawing.children.get("model");
    assert.equal(model.node, ids.d1_layout_1);
    if (nested) {
        // The drawing also owns the definition library. Count model occurrences
        // separately and check that editing one leaves the definition unchanged.
        const template = drawing.children.get(ids.d1_block_2).children.get(ids.d1_e7);
        assert.equal(template.node, ids.d1_e7);
        assert.deepEqual(template.children.get(ids.d1_e6).attributes.get(
            "ifccad::geom::lineSegment").end, [2, 0, 0]);
        for (const outer of [ids.d1_e3, ids.d1_e5]) {
            const inner = model.children.get(outer).children.get(ids.d1_e7);
            const line = inner.children.get(ids.d1_e6);
            assert.equal(line.node, ids.d1_e6);
            assert.deepEqual(line.attributes.get("ifccad::geom::lineSegment").end,
                             [outer === ids.d1_e3 ? end : 2, 0, 0]);
        }
    }
    if (detached) {
        const insert = model.children.get(ids.d1_e63);
        const value = insert.children.get(ids.d1_e64);
        const template = insert.children.get(ids.d1_e172);
        assert.equal(value.attributes.get(ex + "value").text.content[0].text, "d1_e172");
        assert(!value.attributes.has(ex + "definition"));
        assert(!template.attributes.has(ex + "value"));
        assert.equal(value.attributes.get(ex + "tag"), template.attributes.get(ex + "tag"));
        assert.equal(value.attributes.get(ex + "order"), 0);
    }
    if (!heights) return;

    assert.equal(visits.size, 6);
    assert.deepEqual(model.attributes.get(draw), expected.layout);
    const definition = drawing.children.get(ids.d1_block_1);
    assert.deepEqual(definition.attributes.get(draw), expected.block);
    for (let j = 0; j < 6; j++) {
        const id = ids["d1_e" + (63 + 3*j)];
        const insert = model.children.get(id);
        assert.equal(pre.get(id).inherits.block, definition.node);
        assert.deepEqual(insert.attributes.get(draw), expected[id] || expected.block);
        const code = insert.children.get(ids.d1_e172);
        const note = insert.children.get(ids.d1_e173);
        const mt = note.children.get("MText");
        assert.equal(code.node, ids.d1_e172);
        assert.equal(note.node, ids.d1_e173);
        assert.equal(mt.node, ids.default_d1_e173);
        assert.equal(code.attributes.get(ex + "height"), heights[j]);
        assert.equal(mt.attributes.get(ex + "height"), notes[j]);
        assert.equal(code.attributes.get(ex + "value").text.content[0].text,
                     String.fromCharCode(65+j) + "-01");
        assert.equal(code.attributes.get(ex + "attributeId"), ids["d1_e" + (64 + 3*j)]);
        for (const [n, path] of [[code, code.node], [note, note.node], [mt, note.node + "/MText"]]) {
            assert.deepEqual(Object.fromEntries(n.attributes), {
                ...pre.get(n.node).attributes, ...pre.get(id + "/" + path).attributes
            });
        }
    }
}

for (const [name, test] of Object.entries(JSON.parse(readFileSync(0, "utf8")))) {
    runCase(test);
    console.log(name, test.reject ? "CAD rejected: " + test.reject : "OK");
}

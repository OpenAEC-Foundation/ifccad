// Appended by check.compose to the digest-checked buildingSMART modules.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const { graph, ids, slots, geometry, reorder, compatible, incompatible, drop } =
    JSON.parse(readFileSync(0, "utf8"));
const ex = "ifccad::experiment::";
const draw = ex + "drawOrder";
const base = new Map(graph.data.map(n => [n.path, n]));
const original = base.get(ids.d1_block_1).attributes[draw];
const codeKey = slots[ids.d1_e172];
const circleKey = slots[ids.d1_e171];
const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-8[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;
const keys = new Set();
for (const node of graph.data) {
    for (const k of Object.keys(node.children || {})) {
        assert.match(k, uuid);
        assert(!base.has(k) && !keys.has(k));
        keys.add(k);
    }
}
for (const path of base.keys()) {
    for (const segment of path.split("/").slice(1)) assert(keys.has(segment));
}

function instance(layers, id = ids.d1_e63) {
    const data = [...graph.data, ...layers.flat()];
    const root = LoadIfcxFile({...graph, data}, false);
    const drawing = root.children.get(ids.d1);
    const model = drawing.children.get(slots[ids.d1_layout_1]);
    const insert = model.children.get(slots[id]);
    assert.equal(insert.node, id);
    assert.deepEqual([...insert.attributes.get(draw)].sort(), [...insert.children.keys()].sort());
    const note = insert.children.get(slots[ids.d1_e173]);
    const mt = note.children.get(slots[ids.default_d1_e173]);
    assert.equal(mt.attributes.get(ex + "height"), 1.75);
    return insert;
}

const first = instance([]);
const radius = n => n.children.get(circleKey).attributes.get("ifccad::geom::circle").radius;
assert.equal(radius(first), 1.5);
for (const layers of [[geometry, reorder], [reorder, geometry]]) {
    const edited = instance(layers);
    assert.deepEqual(edited.attributes.get(draw), [...original].reverse());
    assert.equal(edited.children.get(circleKey).node, geometry[0].path);
    assert.equal(radius(edited), 3);
    const sibling = instance(layers, ids.d1_e66);
    assert.equal(radius(sibling), 1.5);
    assert.equal(sibling.children.get(circleKey).node, ids.d1_e171);
    assert.deepEqual(sibling.attributes.get(draw), edited.attributes.get(draw));
}
console.log("PASS independent reordering and local replacement in both layer orders");

// A generic composer applies the override through a slot even if its meaning
// changes. These are example CAD checks, not upstream composition errors.
function boundCode(insert) {
    const code = insert.children.get(codeKey);
    assert(code, "orphan override");
    assert.equal(code.attributes.get(ex + "value").text.content[0].text, "A-01");
    assert.equal(code.attributes.get(ex + "tag"), "CODE", "role changed");
    return code;
}
const code = boundCode(instance([compatible]));
assert.equal(code.node, compatible[0].path);
assert.equal(code.attributes.get(ex + "height"), 7);
const changed = instance([incompatible]);
assert.equal(changed.children.get(codeKey).attributes.get(ex + "tag"), "OTHER");
assert.throws(() => boundCode(changed), /role changed/);
assert.throws(() => boundCode(instance([drop])), /orphan override/);
console.log("PASS inherited CODE and nested MText, changed role and orphan override detected");

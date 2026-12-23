// Run via check.compose with the pinned buildingSMART IFCX alpha implementation.
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const op = "usd::xformop", ex = "ifccad::experiment::";
const matrix = node => node.attributes.get(op).transform;
function multiply(a, b) {
    return a.map(row => b.map((_, j) =>
        row.reduce((sum, v, k) => sum + v * b[k][j], 0)));
}
function frame(m, placement) {
    for (const [k, key] of [[0, "xAxis"], [1, "yAxis"], [3, "origin"]]) {
        placement[key].forEach((value, j) => assert(Math.abs(m[k][j] - value) < 1e-10,
            key + " " + m[k][j] + " != " + value));
    }
}

for (const [name, {graph, expected}] of Object.entries(JSON.parse(readFileSync(0, "utf8")))) {
    const local = graph.data.map(n => ({
        path: n.path,
        attributes: Object.fromEntries(Object.entries(n.attributes || {}).filter(([k]) => k.startsWith(ex)))
    }));
    Validate(graph.schemas, FlattenCompositionInput(ToInputNodes(local)));
    const direct = !!graph.schemas[ex + "drawIndex"];
    const root = LoadIfcxFile(graph, false);
    assert.deepEqual([...root.children.keys()], ["d1"]);
    const tested = new Set();
    let bound = 0, unbound = 0;
    function visit(node) {
        if (node.attributes.get(ex + "insert")) {
            const insert = expected[node.node];
            tested.add(node.node);
            assert(node.children.has("Body"));
            assert.equal(node.children.has("Attributes"), !direct);
            assert(!node.attributes.has("ifccad::blockDefinition"));
            const body = node.children.get("Body");
            const geometry = [...body.children.values()];
            const parent = body.attributes.has(op) ? multiply(matrix(body), matrix(node)) : matrix(node);
            if (direct) {
                const ordered = geometry.filter(c => c.attributes.has(ex + "drawIndex"))
                    .sort((a,b) => a.attributes.get(ex + "drawIndex") - b.attributes.get(ex + "drawIndex"));
                assert.deepEqual(ordered.map(c => c.node), insert.geometry);
            } else {
                assert.deepEqual(geometry.map(c => c.node), insert.geometry);
            }
            const group = direct ? body : node.children.get("Attributes");
            const items = [...group.children.values()]
                .filter(n => n.attributes.has("ifccad::blockAttribute"))
                .sort((a,b) => a.attributes.get(ex + "order") - b.attributes.get(ex + "order"));
            assert.equal(items.length, insert.values.length);
            items.forEach((value, k) => {
                const expectedValue = insert.values[k];
                const attrs = value.attributes;
                assert.equal(attrs.get(ex + "attributeId"), expectedValue.id);
                assert.equal(attrs.get(ex + "order"), k);
                const payload = attrs.get("ifccad::blockAttribute");
                assert.equal(payload.tag, expectedValue.tag);
                const onDefinition = direct && attrs.has("ifccad::attributeDefinition");
                const link = onDefinition ? value.node : attrs.get(ex + "template") ?? payload.definition;
                if (onDefinition) assert(!attrs.get("ifccad::attributeDefinition").flags.constant);
                assert.equal(link, expectedValue.definition);
                if (link) bound++; else unbound++;
                const outer = multiply(matrix(value), direct ? parent : matrix(node));
                frame(outer, expectedValue.placement);
                assert.equal(value.children.has("MText"), !!expectedValue.embedded);
                if (expectedValue.embedded) {
                    const embedded = value.children.get("MText");
                    frame(multiply(matrix(embedded), outer), expectedValue.embedded);
                }
            });
        }
        node.children.forEach(visit);
    }
    visit(root);
    assert.deepEqual(tested, new Set(Object.keys(expected)));
    console.log(name, tested.size, "inserts,", bound, "bound,", unbound, "unbound");
}

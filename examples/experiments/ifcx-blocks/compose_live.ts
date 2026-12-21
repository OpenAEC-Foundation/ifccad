// Compose with the digest-checked buildingSMART implementation in check.py.
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const ex = "ifccad::experiment::";
const matrix = "usd::xformop";
// Index the authored edges before composition removes the inheritance map.
function blockTargets(graph, byId) {
    const targets = new Map();
    assert(!Object.hasOwn(graph.schemas, ex+"insert"));
    for (const n of graph.data) {
        assert(!Object.hasOwn(n.attributes || {},ex+"insert"));
        if (!Object.hasOwn(n.inherits || {},"block")) continue;
        const block = byId.get(n.inherits.block);
        assert(block?.attributes?.["ifccad::blockDefinition"]);
        assert(!n.attributes?.["ifccad::blockDefinition"]);
        targets.set(n.path,block);
    }
    return targets;
}

function verifyFlat(name, root, expected, targets) {
    const seen = new Set();
    function point(p, node, w=1) {
        const rows = node.attributes.get(matrix).transform;
        return [0,1,2].map(j => [...p,w].reduce((sum,x,i) => sum+x*rows[i][j],0));
    }
    function close(a,b) {
        assert(a.every((x,j) => Math.abs(x-b[j]) < 1e-10), name+" "+a+" != "+b);
    }
    function frame(node, parent, target, outer=null) {
        for (const [i,key] of ["xAxis","yAxis",null,"origin"].entries()) {
            if (!key) continue;
            const w = i === 3 ? 1 : 0;
            let p = node.attributes.get(matrix).transform[i].slice(0,3);
            if (outer) p = point(p,outer,w);
            close(point(p,parent,w),target[key]);
        }
    }
    function visit(node) {
        assert(!node.attributes.has(ex+"insert"));
        if (targets.has(node.node)) {
            seen.add(node.node);
            const insert = expected[node.node];
            const target = targets.get(node.node);
            assert.deepEqual(node.attributes.get("ifccad::blockDefinition"),
                             target.attributes["ifccad::blockDefinition"]);
            assert(!node.children.has("Body"));
            const members = [...node.children.values()];
            const ordered = members.filter(n => n.attributes.has(ex+"drawIndex"))
                .sort((a,b) => a.attributes.get(ex+"drawIndex") - b.attributes.get(ex+"drawIndex"));
            assert.deepEqual(ordered.map(n => n.node), insert.geometry);
            const values = members.filter(n => n.attributes.has(ex+"value"))
                .sort((a,b) => a.attributes.get(ex+"order") - b.attributes.get(ex+"order"));
            assert.equal(values.length,insert.values.length);
            values.forEach((value,k) => {
                const v = insert.values[k];
                assert.equal(value.attributes.get(ex+"attributeId"),v.id);
                assert.equal(value.attributes.get(ex+"tag"),v.tag);
                const link = value.attributes.has(ex+"definition") ? value.node : undefined;
                assert.equal(link,v.definition);
                frame(value,node,v.placement);
                assert.equal(value.children.has("MText"),!!v.embedded);
                if (v.embedded) frame(value.children.get("MText"),node,v.embedded,value);
            });
        }
        node.children.forEach(visit);
    }
    visit(root);
    assert.deepEqual(seen,new Set(Object.keys(expected)));
    if (name === "nested" || name === "large-base") {
        const model = root.children.get("d1").children.get("model");
        for (const [child,x] of [["2",20],["4",40]]) {
            const outer = model.children.get(child);
            const inner = outer.children.get("d1_e7");
            const line = inner.children.get("d1_e6").attributes.get("ifccad::geom::lineSegment");
            const large = name === "large-base";
            for (const [key,delta] of [["start",0],["end",large ? 4 : 2]]) {
                const u = (large ? 1 : 5)+delta;
                close(point(point(line[key],inner),outer),
                      [x+2*u*Math.cos(.25),2*u*Math.sin(.25),0]);
            }
        }
    }
    console.log(name,seen.size,"direct inserts checked");
}

const input = JSON.parse(readFileSync(0, "utf8"));
for (const [name, {graph, heights, notes, detached, expected}] of Object.entries(input)) {
    const local = graph.data.map(n => ({
        path: n.path,
        attributes: Object.fromEntries(Object.entries(n.attributes || {}).filter(([k]) => k.startsWith(ex)))
    }));
    Validate(graph.schemas, FlattenCompositionInput(ToInputNodes(local)));
    const flat = !graph.schemas[ex+"prototype"];
    const byId = new Map(graph.data.map(n => [n.path, n]));
    const targets = flat ? blockTargets(graph, byId) : null;
    const root = LoadIfcxFile(graph, false);
    assert.deepEqual([...root.children.keys()], ["d1"]);
    if (expected) {
        assert(flat);
        verifyFlat(name, root, expected, targets);
        continue;
    }
    const model = root.children.get("d1").children.get("model");
    assert.equal(model.children.size, 6);
    for (let j = 0; j < 6; j++) {
        const insert = model.children.get(String(j));
        const body = flat ? insert : insert.children.get("Body");
        if (flat) {
            assert(!insert.children.has("Body"));
            assert(!insert.attributes.has(ex+"insert"));
            const block = targets.get(insert.node);
            assert(block);
            assert.deepEqual(insert.attributes.get("ifccad::blockDefinition"),
                             block.attributes["ifccad::blockDefinition"]);
            for (const [k,v] of Object.entries(block.children))
                assert.equal(insert.children.get(k).node, v);
        }
        const values = [...body.children.values()].filter(n => n.attributes.has(ex+"value"))
            .sort((a,b) => a.attributes.get(ex+"order") - b.attributes.get(ex+"order"));
        assert.equal(values.length, 2);
        const [code, note] = values;
        const mt = note.children.get("MText");
        assert.equal(code.attributes.get(ex+"tag"), "CODE");
        assert.equal(note.attributes.get(ex+"tag"), "NOTE");
        assert.equal(code.attributes.get(ex+"value").text.content[0].text,
                     String.fromCharCode(65+j)+"-01");
        assert.equal(code.attributes.get(ex+"height"), heights[j]);
        if (detached) {
            assert(!code.attributes.has(ex+"definition") && !note.attributes.has(ex+"definition"));
            const def = [...body.children.values()].find(n =>
                n.attributes.has(ex+"definition") && n.attributes.get(ex+"tag")==="CODE");
            assert.equal(def.attributes.get(ex+"height"), 6);
            continue;
        }
        assert.equal(code.node, "d1_e172");
        assert.equal(note.node, "d1_e173");
        assert.equal(mt.node, "default_d1_e173");
        assert.equal(mt.attributes.get(ex+"height"), notes[j]);
        // Property-by-property precedence. Also checks inherited frame replacement,
        // concrete runs and the full embedded multiline content for each instance.
        for (const [n, path] of [[code,"d1_e172"], [note,"d1_e173"], [mt,"d1_e173/MText"]]) {
            const template = byId.get(n.node).attributes;
            const authored = byId.get(insert.node+(flat ? "/" : "/Body/")+path).attributes;
            assert(n.attributes.has(matrix));
            assert.deepEqual(Object.fromEntries(n.attributes), {...template, ...authored});
        }
    }
    console.log(name, heights, detached ? "explicit after reimport" : "composed");
}

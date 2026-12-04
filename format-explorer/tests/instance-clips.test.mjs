import test from 'node:test';
import assert from 'node:assert/strict';
import {createInspection} from '../src/inspection-model.mjs';
import {renderInspection} from '../src/inspection-view.mjs';

test('clips remain properties of block/XREF instances and keep source navigation',()=>{
 const clip={boundary:{type:'regular',outline:{type:'rectangle',corners:[[0,0],[5,4]]}},placement:{type:'affine',factors:[{operation:'inverse',transform:{origin:[11,13,17],uAxis:[2,0,0],vAxis:[1,4,0],wAxis:[0,0,-2]}}]},enabled:false,backClip:-3,frontClip:7};
 for(const kind of ['blockInstance','xref']){
  const key='/cad/d1/e9007199254740993',source='/cad/d1/externalSource/1';
  const payload=kind==='xref'?{source}:{definition:'/cad/d1/block/1'};
  const graph={data:[{path:key,attributes:{'ifccad::entity':{},'ifccad::instanceClip':clip,['ifccad::'+kind]:payload}},{path:source,attributes:{'ifccad::externalSource':{name:'Clip source',location:{kind:'uriReference',uri:'Refs/a.ifccad'},source:{format:'ifccad',basePoint:[0,0,0]}}}}]};
  const model=createInspection({presentation:{graph}});
  assert.equal(model.nodes.get(key).type,kind);
  assert.deepEqual(model.nodes.get(key).raw.attributes['ifccad::instanceClip'],clip);
  assert.equal([...model.nodes.values()].some(n=>n.type==='instanceClip'),false);
  const {details}=renderInspection(model,{selection:key,language:'en',inspector:'properties',expanded:new Set(),fieldExpanded:new Set(),fieldCollapsed:new Set()});
  assert.match(details,/instanceClip/);
  assert.match(details,/rectangle/);
  if(kind==='xref')assert.equal(model.nodes.get(key).outgoing.some(e=>e.target===source&&e.kind==='externalSource'),true);
 }
});

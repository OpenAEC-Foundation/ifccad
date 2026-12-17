import test from 'node:test';
import assert from 'node:assert/strict';
import {createInspection} from '../src/inspection-model.mjs';
import {renderInspection} from '../src/inspection-view.mjs';

test('IFC reference navigation reaches its recipe and selected STEP source',()=>{
 const source='/cad/d1/externalSource/1',view='/cad/d1/ifcView/1',definition='/cad/d1/ifcXrefDefinition/1',instance='/cad/d1/e1';
 const graph={data:[
  {path:source,attributes:{'ifccad::externalSource':{name:'Building',location:{kind:'searchFileName',fileName:'building.ifc'},source:{format:'ifc'}}}},
  {path:view,attributes:{'ifccad::ifcView':{kind:'downwardPlan',source,cutOffsetM:1.2,depthM:1.5}}},
  {path:definition,attributes:{'ifccad::ifcXrefDefinition':{view,method:'tracked'}}},
  {path:instance,attributes:{'ifccad::entity':{},'ifccad::xref':{ifcDefinition:definition}}},
 ]};
 const model=createInspection({presentation:{graph}});
 for(const [from,to,kind] of [[instance,definition,'ifcDefinition'],[definition,view,'ifcView'],[view,source,'externalSource']]){
  assert.ok(model.nodes.get(from).outgoing.some(e=>e.target===to&&e.kind===kind),from+' must navigate to '+to);
  assert.ok(model.nodes.get(to).incoming.some(e=>e.source===from),to+' must retain incoming navigation');
 }
});

test('the IFC source picker accepts STEP files while drawing pickers keep their formats',()=>{
 for(const [format,expected] of [['ifc','.ifc'],['dwg','.dwg,.dxf,.ifccad,.ifcx,.cbor']]){
  const key='/cad/d1/externalSource/1';
  const model=createInspection({presentation:{graph:{data:[{path:key,attributes:{'ifccad::externalSource':{name:'Source',location:{kind:'searchFileName',fileName:'building.'+format},source:{format}}}}]}}});
  const {details}=renderInspection(model,{language:'en',view:'drawing',selection:key,expanded:new Set(),inspector:'properties'});
  assert.equal(details.match(/<input type="file" accept="([^"]+)"/)?.[1],expected);
 }
});

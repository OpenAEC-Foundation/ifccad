import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createInspection} from '../src/inspection-model.mjs';
import {createFontSymbolReport,applyFontSymbolResult} from '../src/font-symbol-sources.mjs';

test('file font roles retain their source reference through snapshot outcomes',()=>{
 const snapshot={};
 for(const role of ['font','primaryFile','bigFontFile']){
  const request={requestPath:'/cad/d1/textStyle/1#/font/'+role,fontRole:role,requestedName:'font file',sourcePath:'/cad/d1/externalSource/2'};
  const report=createFontSymbolReport([request],snapshot);
  assert.equal(report.entries[0].sourcePath,request.sourcePath);
  const found=applyFontSymbolResult(report,snapshot,{requestPath:request.requestPath,fontRole:role,status:'found'});
  assert.equal(found.entries[0].sourcePath,request.sourcePath);
 }
});

test('shared file consumers link to one registry and opaque adapter text stays opaque',()=>{
 const graph=JSON.parse(readFileSync(new URL('../../conformance/next/ifccad/valid/shared-file-consumers.ifcx',import.meta.url),'utf8'));
 const model=createInspection({presentation:{format:'ifccad',graph}});
 const sources=model.nodes.get('group:externalSource').children;
 assert.equal(sources.length,5);
 const style=model.nodes.get('/cad/d1/textStyle/1');
 assert.deepEqual(style.outgoing.filter(e=>e.kind==='externalSource').map(e=>e.target),['/cad/d1/externalSource/2','/cad/d1/externalSource/1']);
 for(const id of [1,2])assert.ok(model.nodes.get('/cad/d1/tableDataLink/'+id).outgoing.some(e=>e.target==='/cad/d1/externalSource/5'));
 assert.equal(model.nodes.get('/cad/d1/tableDataLink/3').outgoing.length,0);
});

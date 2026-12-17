import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdtemp,mkdir,writeFile,readFile,readdir,access,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import path from 'node:path';
import {examples} from '../src/examples.mjs';
import {build} from '../scripts/build.mjs';

test('the curated set keeps references and preservation inside the entity catalogue',async()=>{
 assert.equal(examples.length,2);
 const catalogue=examples[0],graph=JSON.parse(await readFile(new URL('../../'+catalogue.sourcePath,import.meta.url),'utf8'));
 for(const binding of catalogue.sources){
  assert.ok(catalogue.assets.includes(binding.path),'only a declared built-in asset may be supplied');
  const source=graph.data.find(n=>n.path==='/cad/d1/externalSource/'+binding.sourceId)?.attributes?.['ifccad::externalSource'];
  assert.equal(source?.source.format,path.extname(binding.path).slice(1));
  assert.equal(source?.location.fileName,path.basename(binding.path),'binding selects the exact authored source');
 }

 for(const format of ['IFCCAD']){
  const selected=examples.filter(example=>example.format===format);
  assert.deepEqual(selected.map(example=>example.name),['Entity catalogue','House floor plan']);
  const files=(await readdir(new URL('../../examples/'+format.toLowerCase()+'/',import.meta.url))).filter(file=>/\.(ifcx|json)$/.test(file)).sort();
  for(const example of selected){
   assert.match(example.path,/\.ifccad$/);
   assert.ok(files.includes(path.basename(example.sourcePath)));
  }
 }
});

test('site assembly removes retired example files while keeping the curated set',async()=>{
 const root=await mkdtemp(path.join(tmpdir(),'explorer-curated-'));
 try{
  await mkdir(path.join(root,'examples/ifccad'),{recursive:true});
  await writeFile(path.join(root,'examples/ifccad/retired.ifcx'),'obsolete');
  await writeFile(path.join(root,'examples/ifccad/text.ifcx'),'old regression asset');
  await writeFile(path.join(root,'examples/ifccad/attributes.ifcx'),'focused regression drawing');
  await writeFile(path.join(root,'examples/ifccad/splines.ifcx'),'focused regression drawing');
  await writeFile(path.join(root,'examples/ifccad/entities.ifcx'),'old catalogue name');
  await writeFile(path.join(root,'examples/ifccad/house.ifcx'),'old house name');
  await writeFile(path.join(root,'examples/hello-line-patterns.ifcx'),'obsolete');
  await build({outputRoot:root,ocsRoot:path.join(root,'absent-ocs'),wasmRoot:path.join(root,'absent-wasm')});
  await assert.rejects(access(path.join(root,'examples/ifccad/retired.ifcx')),{code:'ENOENT'});
  await assert.rejects(access(path.join(root,'examples/ifccad/text.ifcx')),{code:'ENOENT'});
  await assert.rejects(access(path.join(root,'examples/ifccad/attributes.ifcx')),{code:'ENOENT'});
  await assert.rejects(access(path.join(root,'examples/ifccad/splines.ifcx')),{code:'ENOENT'});
  await assert.rejects(access(path.join(root,'examples/hello-line-patterns.ifcx')),{code:'ENOENT'});
  assert.deepEqual((await readdir(path.join(root,'examples/ifccad'))).sort(),['building.ifc','catalogue-source.dwg','entities.ifccad','house.ifccad']);
  for(const example of examples){
   assert.deepEqual(await readFile(path.join(root,example.path)),await readFile(new URL('../../'+example.sourcePath,import.meta.url)));
  }
 }finally{await rm(root,{recursive:true,force:true});}
});

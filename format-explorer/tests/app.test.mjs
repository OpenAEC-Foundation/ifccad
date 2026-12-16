import {nativeExportRequest} from '../src/native-request.mjs';
import * as hatchExport from '../src/hatch-export.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import vm from 'node:vm';
import {decodeBase64} from '../src/browser-client.mjs';
import {translate} from '../src/i18n.mjs';
import {createCadPreviewController} from '../src/cad-preview.mjs';
import {ifccadEncoding} from '../src/ifccad-encoding.mjs';
import * as cadFormats from '../src/cad-formats.mjs';
const initializeWorkspace=()=>({t:(key,v)=>translate('nl',key,v),show(){},clear(){},selectTab(){},setStatus(){},setLoading(){},clearLoading(){},setCadReport(){}});
const conversionOptions=()=>({tolerance:{mode:'default'}});
const examples=[];
const withNativeSnapshot=client=>({async open(...args){const result=await client.open(...args);return {...result,...(result.validation?.strictAvailable&&!result.failure?{nativeFile:{format:'ifccad',fileName:'drawing.ifcx',base64:'AQI=',byteLength:2}}:{})};}});

test('pane switches keep unsupported shared-route tolerance controls hidden',async()=>{
 const elements=new Map(),element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:true,value:''});return elements.get(id);};
 let onTab;
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace:options=>{onTab=options.onTab;return {...initializeWorkspace(),state:{tab:'overview'}};},conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(){return {validation:{strictAvailable:true},conversionCapabilities:{ifccad:{adjustableTolerance:false}}};}}),initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},show(){},hide(){},select:async()=>{}}),initializeToleranceSettings:()=>({selected:()=>({mode:'default'}),setReport(){},apply(){},setView(view){element('tolerance-open').hidden=view==='conversion';element('tolerance-fields').hidden=false;}}),AbortController});
 element('file').files=[{name:'drawing.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();
 for(const view of ['drawing','overview','conversion','overview']){
  onTab(view);
  assert.equal(element('tolerance-open').hidden,true,view+' must not advertise an unsupported numeric guarantee');
  assert.equal(element('tolerance-fields').hidden,true,view+' must not expose unsupported options');
 }
});

test('native download asks for an encoding before starting the requested download',async()=>{
 const elements=new Map(),requests=[];
 const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,hidden:true,value:'',setAttribute(){},getBoundingClientRect:()=>({left:20,bottom:80}),style:{},showPopover(){this.visible=true;},hidePopover(){this.visible=false;}});return elements.get(id);};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},innerWidth:1000,innerHeight:800,createFileClient:()=>({async open(request){requests.push(request);return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>({clear(){},setSource(){},cancel(){},select:async()=>{}}),AbortController});
 element('file').files=[{name:'drawing.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];
 await element('open').onclick();await element('export').onclick();
 assert.equal(requests.length,1);assert.equal(element('native-download-menu').visible,true);
 for(const encoding of ['cbor','cbor-zstd','json']){
  await element('export').onclick();await element('native-'+encoding).onclick();
  assert.equal(element('native-download-menu').visible,false);
  assert.equal(requests.at(-1).export.format,'ifccad');
  assert.equal(requests.at(-1).export.encoding,encoding==='json'?undefined:encoding);
 }
 element('file').files=[];await element('file').onchange();
 assert.equal(element('native-download-menu').visible,false);assert.equal(element('export').disabled,true);
});
test('shared route disables unavailable spline capture',async()=>{
 const elements=new Map(),requests=[];const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:false,value:'',checked:false});return elements.get(id);};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(request){requests.push(request);return {validation:{strictAvailable:true},reader:{version:'AC1032'}};}}),initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},select(){return Promise.resolve();}}),AbortController});
 element('drawing-format').value='ifccad';element('file').files=[{name:'spline.dxf',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];element('file').onchange();await element('open').onclick();assert.equal(requests[0].preserveSplines,false);
 element('preserve-splines').checked=false;await element('open').onclick();assert.equal(requests[1].preserveSplines,false);
 element('file').files=[{name:'next.dwg',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];element('file').onchange();await element('open').onclick();assert.equal(requests[2].preserveSplines,false);
});
test('opening CAD follows the source format/version before preparing output and keeps later manual settings',async()=>{
 const elements=new Map(),selected=[];const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:false,value:'',checked:false});return elements.get(id);};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(){return {validation:{strictAvailable:true},reader:{version:'AC1027'}};}}),initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},select(value){selected.push(value);return Promise.resolve();}}),AbortController});
 element('preview-format').value='dxf';element('preview-version').value='AC1032';element('file').files=[{name:'source.DWG',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();
 assert.equal(element('preview-format').value,'dwg');assert.equal(element('preview-version').value,'AC1027');assert.equal(selected[0].format,'dwg');assert.equal(selected[0].version,'AC1027');
 element('preview-format').value='dxf';element('preview-version').value='AC1018';await element('apply-settings').onclick();assert.equal(selected.at(-1).version,'AC1018');
 element('file').files=[{name:'source.dxf',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();assert.equal(element('preview-format').value,'dxf');assert.equal(element('preview-version').value,'AC1027');
});
test('unsupported source versions are identified and a native file clears that note',async()=>{
 const elements=new Map();const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:false,value:'',checked:false});return elements.get(id);};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(){return {validation:{strictAvailable:true},reader:{version:'AC1009'}};}}),initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},select(){return Promise.resolve();}}),AbortController});
 element('preview-version').value='AC1027';element('file').files=[{name:'old.dxf',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();assert.equal(element('preview-version').value,'AC1027');assert.equal(element('cad-source-settings-note').hidden,false);assert.match(element('cad-source-settings-note').textContent,/AC1009.*AC1027/);
 element('file').files=[{name:'native.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();assert.equal(element('cad-source-settings-note').hidden,true);assert.equal(element('preview-version').value,'AC1027');
});
test('opening prepares the native snapshot without starting CAD output or the viewer',async()=>{
 const elements=new Map(),calls=[];
 const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:false,value:''});return elements.get(id);};
 const preview=createCadPreviewController({openExport:request=>calls.push(request),openSession:()=>{throw Error('viewer must stay closed');}});
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(){return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>preview,AbortController});
 element('file').files=[{name:'new.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();await preview.prepare();
 assert.equal(element('open').disabled,false);assert.equal(preview.state.visible,false);assert.deepEqual(calls,[]);assert.equal(preview.state.download.fileName,'drawing.ifcx');
});

test('opening and converting show actual progress and cancellation also stops pending reads',async()=>{
 const elements=new Map(),progress=[],requests=[];let resolveRead;
 const element=id=>{assert.notEqual(id,'cancel','the retired toolbar button must not be accessed');if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:false,value:''});return elements.get(id);};
 const workspace={...initializeWorkspace(),setLoading(value){progress.push(value);},clearLoading(){progress.push(null);}};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace:()=>workspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(r,{onProgress}){requests.push(r);onProgress('converting');return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>({clear(){},setSource(){},select(){return Promise.resolve();},cancel(){}}),AbortController});
 element('drawing-format').value='ifccad';element('file').files=[{name:'slow.dxf',size:1,arrayBuffer:()=>new Promise(r=>{resolveRead=r;})}];
 const pending=element('open').onclick();assert.equal(progress.at(-1)?.phase,'loading');assert.equal(progress.at(-1)?.name,'slow.dxf');assert.equal(element('open').disabled,true);
 element('loading-cancel').onclick();assert.equal(progress.at(-1),null);assert.equal(element('open').disabled,false);resolveRead(new ArrayBuffer(1));await pending;assert.equal(requests.length,0);
 element('file').files=[{name:'drawing.dxf',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();
 assert.ok(progress.some(p=>p?.action==='convertingTo'&&p?.format==='IFCCAD'));assert.ok(progress.some(p=>p?.phase==='converting'));assert.equal(progress.at(-1),null);
});

test('file toolbar has no duplicate cancel action while loading keeps its cancellation control',async()=>{
 const html=await readFile(new URL('../src/index.html',import.meta.url),'utf8');
 assert.doesNotMatch(html,/id="cancel"/);
 assert.match(html,/id="loading-cancel"/);
});
test('opening another file preserves the active workspace tab',async()=>{
 const elements=new Map(),switched=[];const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:false,value:''});return elements.get(id);};
 const workspace={...initializeWorkspace(),state:{tab:'conversion'},selectTab(name){switched.push(name);this.state.tab=name;}};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace:()=>workspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(){return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>({clear(){},setSource(){},select(){return Promise.resolve();},cancel(){}}),AbortController});
 element('file').files=[{name:'new.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();
 assert.deepEqual(switched,[]);assert.equal(workspace.state.tab,'conversion');
});

test('unsupported spline capture remains hidden and cannot be enabled through the checkbox',async()=>{
 const elements=new Map(),requests=[];
 const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:true,value:'',checked:false});return elements.get(id);};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(request){requests.push(request);return {validation:{strictAvailable:true},presentation:{opaqueEntityCount:request.preserveSplines?1:0}};}}),initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},select(){return Promise.resolve();}}),AbortController});
 element('file').files=[{name:'spline.dxf',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];
 element('drawing-format').value='ifccad';await element('file').onchange();
 assert.equal(element('preservation-control').hidden,true);
 element('preserve-splines').checked=true;
 await element('open').onclick();assert.equal(requests[0].preserveSplines,false);
 assert.equal(element('preserve-splines').disabled,true);
 element('preserve-splines').onchange();
 assert.equal(element('preservation-control').hidden,true);await element('apply-settings').onclick();assert.equal(requests.length,1);
});

test('a file read failure is visible and cannot export the previously opened drawing',async()=>{
 const elements=new Map();
 const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:true});return elements.get(id);};
 let calls=0;
 const client={async open(){calls++;return {validation:{strictAvailable:true}};}};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>client,initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},select(){return Promise.resolve();}}),AbortController});
 element('file').files=[{name:'first.dxf',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];
 await element('open').onclick();
 assert.equal(element('export').disabled,false);
 element('file').files=[{name:'locked.dxf',size:1,arrayBuffer:async()=>{throw new Error('NotReadableError');}}];
 await element('open').onclick();
 assert.match(element('status').textContent,/bestand.*niet.*gelezen/i);
 assert.equal(element('export').disabled,true);
 assert.equal(element('open').disabled,false);
 assert.equal(element('drawing').hidden,true);
 await element('export').onclick();
 assert.equal(calls,1);
});

test('CAD download uses the shared preview choice while IFCCAD download is independent',async()=>{
 const elements=new Map();const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:true,value:''});return elements.get(id);};
 const requests=[],links=[],blobs=[];const client={async open(request){requests.push(request);return {validation:{strictAvailable:true},...(request.export?{export:{download:{base64:'AQI=',fileName:'drawing.'+request.export.format}}}:{})};}};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element,createElement(){const link={click(){this.clicked=true;}};links.push(link);return link;}},createFileClient:()=>client,initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},select(){return Promise.resolve();}}),AbortController,decodeBase64,Blob,URL:{createObjectURL(blob){blobs.push(blob);return 'blob:test';},revokeObjectURL(){}},setTimeout(){}});
 element('file').files=[{name:'drawing.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];
 await element('open').onclick();
 element('preview-format').value='dwg';element('preview-version').value='AC1027';
 await element('cad-download').onclick();
 await element('native-json').onclick();
 assert.deepEqual(JSON.parse(JSON.stringify(requests[1].export)),{format:'dwg',version:'AC1027'});
 assert.deepEqual(JSON.parse(JSON.stringify(requests[2].export)),{format:'ifccad'});
 assert.deepEqual(links.map(link=>[link.download,link.clicked]),[['drawing.dwg',true],['drawing.ifccad',true]]);
 for(const blob of blobs)assert.deepEqual([...new Uint8Array(await blob.arrayBuffer())],[1,2]);
});

test('opening in overview also shows the prepared drawing without another conversion',async()=>{
 const elements=new Map(),element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:false,value:''});return elements.get(id);};let conversions=0;
 let finishSession;const preview=createCadPreviewController({openExport:async()=>{conversions++;return {validation:{strictAvailable:true},export:{requestedVersion:'AC1032',download:{format:'dxf',base64:'AQI=',byteLength:2}}};},openSession:()=>new Promise(resolve=>{finishSession=resolve;})});
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace:()=>({...initializeWorkspace(),state:{tab:'overview'}}),conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(){return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>preview,AbortController});
 element('file').files=[{name:'drawing.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];const opened=element('open').onclick();
 assert.equal(await Promise.race([opened.then(()=>true),new Promise(resolve=>setImmediate(()=>resolve(false)))]),true,'opening must not wait for CAD viewer startup');
 finishSession({async replaceGenerated(){},close(){}});await preview.show();
 assert.equal(preview.state.visible,true);assert.equal(preview.state.viewerReady,true);assert.equal(preview.state.download.format,'ifccad');assert.equal(conversions,0);
});

test('failed CAD output retains the validated native input and its download controls',async()=>{
 for(const transportFailure of [false,true]){
  const elements=new Map(),element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:true,value:''});return elements.get(id);};
  const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
  vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(request){if(request.export){if(transportFailure)throw Error('DWG output failed');return {validation:{strictAvailable:false},failure:{message:'DWG output failed'}};}return {validation:{strictAvailable:true},presentation:{format:'ifccad'}};}}),initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},select(){return Promise.resolve();}}),AbortController});
  element('preview-format').value='dwg';element('preview-version').value='AC1027';element('file').files=[{name:'input.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();await element('cad-download').onclick();
  assert.equal(element('export').disabled,false);assert.equal(element('cad-download').disabled,false);assert.match(element('content-title').textContent,/IFCCAD/);assert.equal(element('status').textContent,'DWG output failed');assert.equal(element('status').hidden,false);
 }
});

test('the current drawing explorer opens IFCCAD and downloads its native IFCX format',async()=>{
 const elements=new Map(),requests=[];
 const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:true,value:''});return elements.get(id);};
 const client={async open(request){requests.push(request);return {validation:{strictAvailable:true},presentation:{format:'ifccad'}};}};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>client,initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},select(){return Promise.resolve();}}),AbortController});
 element('file').files=[{name:'hello.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];
 await element('open').onclick();await element('native-json').onclick();
 assert.equal(requests[0].kind,'ifccad');assert.equal(requests[1].export.format,'ifccad');
 assert.match(element('export').title,/IFCCAD/);assert.match(element('content-title').textContent,/IFCCAD/);
 element('file').files=[{name:'returned.dxf',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();assert.equal(requests[2].drawingFormat,'ifccad');
});

test('opening CAD always targets IFCCAD without a redundant format selector',async()=>{
 const html=await readFile(new URL('../src/index.html',import.meta.url),'utf8');
 assert.doesNotMatch(html,/id="drawing-format(?:-control|-label)?"/);
 const elements=new Map(),requests=[];
 const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:false,value:''});return elements.get(id);};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(request){requests.push(request);return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>({clear(){},setSource(){},cancel(){},select:async()=>{}}),AbortController});
 for(const name of ['drawing.DWG','drawing.dxf']){
  element('file').files=[{name,size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];
  await element('file').onchange();await element('open').onclick();
  assert.equal(requests.at(-1).drawingFormat,'ifccad');
 }
});

test('a late file read cannot replace a newer source',async()=>{
 const elements=new Map(),requests=[];const element=id=>{if(!elements.has(id))elements.set(id,{disabled:false,textContent:'',hidden:false,value:''});return elements.get(id);};let resolveRead;
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(r){requests.push(r);return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>({clear(){},setSource(){},updateSource(){},cancel(){},select(){return Promise.resolve();}}),AbortController});
 element('file').files=[{name:'first.ifcx',size:1,arrayBuffer:()=>new Promise(r=>{resolveRead=r;})}];const pending=element('open').onclick();
 element('file').files=[{name:'second.ifcx',size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();resolveRead(new ArrayBuffer(1));await pending;
 assert.deepEqual(requests.map(r=>r.name),['second.ifcx']);
});

test('CBOR and Zstd files use the native IFCCAD route',async()=>{
 const elements=new Map(),requests=[],element=id=>{if(!elements.has(id))elements.set(id,{disabled:false,hidden:true,value:''});return elements.get(id);};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 vm.runInNewContext(code,{nativeExportRequest,withNativeSnapshot,initializeWorkspace,conversionOptions,examples,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element},createFileClient:()=>({async open(request){requests.push(request);return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>({clear(){},setSource(){},cancel(){},select:async()=>{}}),AbortController});
 for(const name of ['drawing.ifccad.cbor','drawing.ifccad.cbor.zst','drawing.CBOR','drawing.zst']){
  element('file').files=[{name,size:1,arrayBuffer:async()=>new ArrayBuffer(1)}];await element('open').onclick();
  assert.equal(requests.at(-1).kind,'ifccad');assert.equal(requests.at(-1).name,name);
 }
});


test('curated catalogue binds only its explicitly supplied DWG source to the opened drawing',async()=>{
 const elements=new Map(),loaded=[],statuses=[],curated=[];
 const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:true,value:'',files:[],append(){}});return elements.get(id);};
 const preview={clear(){},setSource(){},updateSource(){},cancel(){},show(){},hide(){},select:async()=>{},async loadExternalSource(id,file){loaded.push({id,name:file.name,bytes:Array.from(new Uint8Array(await file.arrayBuffer()))});return {sourceStatus:'Loaded'};}};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 const context=vm.createContext({nativeExportRequest,withNativeSnapshot,initializeWorkspace:()=>({...initializeWorkspace(),state:{tab:'overview'},setExternalSourceStatus(id,status){statuses.push({id,status});}}),conversionOptions,examples:curated,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element,createElement:()=>({})},createFileClient:()=>({async open(){return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>preview,AbortController,fetch:async path=>({ok:true,arrayBuffer:async()=>Uint8Array.from(path.endsWith('.dwg')?[65,67,49,48,51,50]:[1,2]).buffer})});
 vm.runInContext(code,context);
 curated.push({format:'IFCCAD',name:'Entity catalogue',path:'examples/ifccad/entities.ifccad',sources:[{sourceId:'2',path:'examples/ifccad/catalogue-source.dwg'}]});
 await vm.runInContext('openExample("examples/ifccad/entities.ifccad")',context);
 assert.deepEqual(loaded,[{id:'2',name:'catalogue-source.dwg',bytes:[65,67,49,48,51,50]}]);
 assert.equal(statuses.at(-1)?.status.status,'Loaded');
});


test('a late bundled catalogue source cannot bind to a newer drawing',async()=>{
 const elements=new Map(),loaded=[],curated=[];
 const element=id=>{if(!elements.has(id))elements.set(id,{hidePopover(){},disabled:false,textContent:'',hidden:true,value:'',files:[],append(){}});return elements.get(id);};
 let sourceRequested,replySource;const requested=new Promise(resolve=>{sourceRequested=resolve;});
 const preview={clear(){},setSource(){},updateSource(){},cancel(){},show(){},hide(){},select:async()=>{},async loadExternalSource(...args){loaded.push(args);return {sourceStatus:'Loaded'};}};
 const code=(await readFile(new URL('../src/app.mjs',import.meta.url),'utf8')).replace(/^import .*;\r?\n/gm,'').replace('client=createFileClient()', 'client=withNativeSnapshot(createFileClient())');
 const context=vm.createContext({nativeExportRequest,withNativeSnapshot,initializeWorkspace:()=>({...initializeWorkspace(),state:{tab:'overview'},setExternalSourceStatus(){}}),conversionOptions,examples:curated,ifccadEncoding,...cadFormats,...hatchExport,document:{getElementById:element,createElement:()=>({})},createFileClient:()=>({async open(){return {validation:{strictAvailable:true}};}}),initializeCadPreview:()=>preview,AbortController,fetch:async path=>{if(path.endsWith('.dwg')){sourceRequested();return new Promise(resolve=>{replySource=resolve;});}return {ok:true,arrayBuffer:async()=>new ArrayBuffer(1)};}});
 vm.runInContext(code,context);
 curated.push({format:'IFCCAD',path:'examples/ifccad/entities.ifccad',sources:[{sourceId:'2',path:'examples/ifccad/catalogue-source.dwg'}]});
 const pending=vm.runInContext('openExample("examples/ifccad/entities.ifccad")',context);
 await requested;
 context.nextFile={name:'my-drawing.ifccad',size:1,arrayBuffer:async()=>new ArrayBuffer(1)};
 await vm.runInContext('openFile(nextFile)',context);
 replySource({ok:true,arrayBuffer:async()=>new ArrayBuffer(1)});await pending;
 assert.deepEqual(loaded,[],'old example bytes must never be supplied to the current user drawing');
});


test('curated reference assets keep both drawing and IFC source IDs explicit',async()=>{
 const {examples:catalogueExamples}=await import('../src/examples.mjs');
 const catalogue=catalogueExamples.find(example=>example.name==='Entity catalogue');
 assert.deepEqual(catalogue.sources,[
  {sourceId:'2',path:'examples/ifccad/catalogue-source.dwg'},
  {sourceId:'3',path:'examples/ifccad/building.ifc'},
 ]);
 for(const source of catalogue.sources)assert.ok(catalogue.assets.includes(source.path));
});

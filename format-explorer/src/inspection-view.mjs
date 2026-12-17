import {dimensionPresentation,dimensionFieldLabel,dimensionValueLabel,isDimensionNode,renderDimensionLabel} from './dimension-view.mjs';
import {widthPresentation,effectiveWidthPresentation} from './polyline-widths.mjs';
import {hatchValues,hatchSummary} from './hatch-view.mjs';
import {translate} from './i18n.mjs';
import {inspectionNavigation} from './inspection-navigation.mjs';
import {ifcxNodeJson} from './presentation-json.mjs';
export const escapeHtml=value=>String(value??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
export function renderExternalSourceChoices(source,language){
 const e=escapeHtml,t=key=>translate(language,key),resources=source.resources||[{id:'1',name:t('externalSource.currentDrawing')}];
 const attrs=(owner,id,locator)=>' data-owner-resource="'+e(owner)+'" data-source-id="'+e(id)+'"'+(locator!==undefined?' data-source-locator="'+e(locator)+'"':'');
 const reuse=(owner,id,locator)=>'<label>'+e(t('externalSource.reuse'))+'<select data-reuse-source-id="'+e(source.id)+'"'+attrs(owner,id,locator)+'><option value="">'+e(t('externalSource.chooseExisting'))+'</option>'+resources.map(r=>'<option value="'+e(r.id)+'">'+e(r.id==='1'?t('externalSource.currentDrawing'):r.name)+'</option>').join('')+'</select></label>';
 const seen=new Set(),nested=(source.nestedSources||[]).filter(row=>{if(row.rootSourceId&&row.rootSourceId!==source.id)return false;const key=JSON.stringify([row.ownerResource,row.sourceId,row.locator]);if(seen.has(key))return false;seen.add(key);return true;});
 return reuse('1',source.id)+(nested.length?'<h4>'+e(t('externalSource.nested'))+'</h4>'+nested.map(row=>'<fieldset><legend>'+e(row.name)+'</legend><p>'+e(row.locator)+'</p><p>'+e(t('externalSource.status.'+row.status))+'</p>'+(row.diagnostic?'<p>'+e(row.diagnostic)+'</p>':'')+(row.ownerResource?'<label>'+e(t('externalSource.choose'))+'<input type="file" accept=".dwg,.dxf,.ifccad,.ifcx,.cbor" data-external-source-id="'+e(source.id)+'"'+attrs(row.ownerResource,row.sourceId,row.locator)+'></label>'+reuse(row.ownerResource,row.sourceId,row.locator):'')+'</fieldset>').join(''):'');
}
export function itemTitle(node,language){return node.type==='drawing'?translate(language,'drawing')+(node.key==='drawing'?'':' · '+node.title):node.type==='group'||node.type==='file'?translate(language,node.title):['node','layer','layers','layout','linePattern','linePatterns','symbolSource','symbolSources','blockDefinition','blockDefinitions','table','stream'].includes(node.type)?node.title:translate(language,node.type==='dimensionStyles'?'dimensionStyle':node.type)+' · '+node.title;}
export function renderInspection(model,state){
 const chevron='<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5.5 3 L10.5 8 L5.5 13"/></svg>';
 const {language,selection,expanded,inspector}=state,t=(k,v)=>translate(language,k,v),e=escapeHtml;
 const summary=(value,field,owner)=>value===null?'null':Array.isArray(value)?(value.length<=4&&value.every(v=>typeof v!=='object')?'['+value.map(v=>e(v)).join(', ')+']':t('items',{count:value.length})):typeof value==='object'?t('fields',{count:Object.keys(value).length}):typeof value==='boolean'?t(value?'yes':'no'):e(isDimensionNode(model.nodes.get(owner))?dimensionValueLabel(field,value,language):value);
 const keyLabel=(key,owner)=>isDimensionNode(model.nodes.get(owner))?dimensionFieldLabel(key,language):t(key.replace(/^ifccad::geom::|^ifccad::/,''));
 const jump=(key,label)=>'<button class="reference" data-select="'+e(key)+'">'+e(label)+' ↗</button>';
 const navigation=inspectionNavigation(model,state),roots=navigation.roots;
 const displayChildren=n=>navigation.children.get(n.key)||[];
 const forced=new Set(navigation.path(selection));
 const collection=state.collection?navigation.collection(state.collection):navigation.forSelection(selection);
 function propertyGroup(label,path,owner,children,openByDefault=false){
  const fieldId=JSON.stringify([owner,path]);
  const open=!state.fieldCollapsed?.has(fieldId)&&(openByDefault||state.fieldExpanded?.has(fieldId));
  return '<details class="inspector-field" data-field-id="'+e(fieldId)+'"'+(open?' open':'')+
   '><summary>'+chevron+'<span class="property-label">'+e(label)+'</span></summary><div class="field-children">'+children+'</div></details>';
 }
 function propertyRow(label,content){
  return '<div class="inspector-field field-value"><span class="property-label">'+e(label)+'</span><span class="field-content">'+content+'</span></div>';
 }
 function fields(value,path=[],depth=0,owner=''){
  if(value===null||typeof value!=='object'||depth>16)return '';
  const entries=Object.entries(value),ownerNode=navigation.nodes.get(owner);
  const sweep=path.length===1&&path[0].startsWith('ifccad::geom::')&&path[0]!=='ifccad::geom::placement'
   ?ownerNode?.extrusion:undefined;
  function renderField([key,v]){
   const next=[...path,key];
   const attributeField=next[1]==='fields'&&['ifccad::attributeDefinition','ifccad::blockAttribute'].includes(next[0]);
   const labelKey='attributeField.'+key,attributeLabel=attributeField?t(labelKey):labelKey;
   const label=attributeLabel!==labelKey?attributeLabel:key==='ifccad::layout'?t('layoutProperties'):keyLabel(key,owner);
   if(key==='widths'&&path.at(-1)==='ifccad::geom::planarPolyline')return propertyGroup(t('width.title'),next,owner,widthPresentation(v,language),true);
   const fieldTarget=()=>model.nodes.get(ownerNode?.outgoing.find(link=>link.field===next.join('.'))?.target);
   if(path.length===1&&((path[0]==='ifccad::modelViewState'&&key==='currentModelUcs')||(path[0]==='ifccad::paperCanvas'&&key==='currentUcs'))){
    if(v==null)return propertyRow(label,e(t('unspecified')));
    if(v.kind==='World')return propertyRow(label,e(t('ucsWorld')));
    const target=v.kind==='Named'&&fieldTarget();
    if(target)return propertyRow(label,jump(target.key,target.title));
   }
   if(path.length===1&&path[0]==='ifccad::paperCanvas'&&key==='activeContext'){
    if(v==null)return propertyRow(label,e(t('unspecified')));
    if(v.kind==='Canvas')return propertyRow(label,e(t('paperCanvas')));
    const viewport=v.kind==='Viewport'&&fieldTarget();
    if(viewport)return propertyRow(label,jump(viewport.key,itemTitle(viewport,language)));
   }
   if(path.length===1&&path[0]==='ifccad::modelViewState'&&key==='activeModelWindow'&&v==null){
    return propertyRow(label,e(t('unspecified')));
   }
   const linkedArray=Array.isArray(v)&&ownerNode?.outgoing.some(link=>link.field.startsWith(next.join('.')+'.'));
   const composite=v!==null&&typeof v==='object'&&(linkedArray||!(Array.isArray(v)&&v.length<=4&&v.every(item=>item===null||typeof item!=='object')));
   if(composite){
    let children=fields(v,next,depth+1,owner);
    if(key==='ifccad::annotation')children+='<p class="secondary">'+e(t('annotation.savedHelp'))+'</p>';
    return propertyGroup(label,next,owner,children,depth===0);
   }
   const target=fieldTarget();
   if(target)return propertyRow(label,jump(target.key,itemTitle(target,language)));
   if(path[0]==='ifccad::annotation'&&key==='mode'&&typeof v==='string'){
    const modeKey='annotation.'+v,mode=t(modeKey);
    return propertyRow(label,e(mode===modeKey?v:mode));
   }
   return propertyRow(label,summary(v,key,owner));
  }
  const visible=entries.slice(0,100);
  let html;
  if(path.length===1&&path[0]==='ifccad::drawing'){
   const counters=visible.filter(([key])=>/^next[A-Z][A-Za-z]*Id$/.test(key));
   const counterNames=new Set(counters.map(([key])=>key));
   html=visible.filter(([key])=>!counterNames.has(key)).map(renderField).join('');
   if(counters.length)html+=propertyGroup(t('idCounters'),[...path,'idCounters'],owner,counters.map(renderField).join(''));
  }else{
   html=visible.filter(([key])=>!sweep||key!=='thickness').map(renderField).join('');
  }
  if(sweep){
   const num=value=>Object.is(value,-0)?'-0':String(value);
   html+=propertyRow(t('extrusion.title'),e(num(sweep.thickness)+' '+(sweep.unit??t('extrusion.paperUnits'))));
   html+=propertyRow(t('extrusion.direction'),e('['+sweep.direction.map(num).join(', ')+']'));
   html+='<p class="secondary">'+e(t('extrusion.help'))+'</p>';
  }
  return html+(entries.length>100?'<div class="secondary">'+e(t('items',{count:entries.length}))+' · JSON</div>':'');
 }
 function tree(keys,seen=new Set()){return keys.map(key=>{const n=navigation.nodes.get(key);if(!n)return '';const children=displayChildren(n).length,open=expanded.has(key),cycle=seen.has(key);return '<div><div class="tree-row'+(key===selection?' selected':'')+'">'+(children&&!cycle?'<button class="tree-expand" data-toggle="'+e(key)+'" aria-expanded="'+open+'" aria-label="'+e(itemTitle(n,language))+'">'+chevron+'</button>':'<span class="tree-expand"></span>')+'<button class="tree-item" data-select="'+e(key)+'"'+(key===selection?' aria-current="true"':'')+'><span>'+e(itemTitle(n,language))+'</span>'+(n.type==='group'?'<span class="group-count">'+n.children.length+'</span>':'')+'</button></div>'+(open&&!cycle?'<div class="tree-children">'+tree(navigation.isLarge(key)?displayChildren(n).filter(child=>forced.has(child)):displayChildren(n),new Set([...seen,key]))+'</div>':'')+'</div>';}).join('');}
 const treeHtml=tree(roots),node=navigation.nodes.get(selection);if(!node)return {tree:treeHtml,details:'<p class="secondary">'+e(t('noSelection'))+'</p>',more:false,collection};
 const value=node.values,heading='<h2>'+e(itemTitle(node,language))+'</h2><div class="identity">'+e(node.key)+'</div>';
 let details=heading;
 if(node.drawPosition!=null)details+='<p class="secondary">'+e(t('drawPosition'))+': '+(node.drawPosition+1)+'</p>';
 if(inspector==='source'){
  if(model.format==='ifccad'&&node.raw){details+='<p class="secondary">'+e(t(model.binary?'decodedNodeHelp':'compositionHelp'))+'</p><details open><summary>'+e(t(model.binary?'decodedNode':'effectiveNode'))+'</summary><pre>'+e(ifcxNodeJson(node.raw))+'</pre></details>';if(!model.binary)for(const f of node.fragments)details+='<details><summary>'+e(t('fragment',{index:f.index}))+' · data['+f.index+']</summary><pre>'+e(JSON.stringify(f.value,null,2))+'</pre></details>';}
  else details+='<h3>'+e(t(['stream','table'].includes(node.type)?'storageJson':'inspectionJson'))+'</h3><pre>'+e(JSON.stringify(node.sourceValues||value,null,2))+'</pre>';
 }else{
 if(node.workspace)details+='<p class="secondary">'+e(t('coordinateDomain'))+': '+e(t(node.workspace.coordinateDomain))+(node.workspace.unit?' · '+e(t('unitLabel',{unit:node.workspace.unit})): '')+'</p>';
 const hatch=hatchValues(node);if(hatch)details+='<p class="secondary">'+e(hatchSummary(hatch,language))+'</p>';
 if(['solid','trace'].includes(node.type)){
  if(node.filledEvidence){details+='<p class="secondary">'+e(t('filled.positions'))+'</p><p class="secondary">'+e(t(node.filledEvidence.surfaceCoverage==='Proven'?'filled.surfaceProven':'filled.surfaceUnassessed'))+'</p>';}
  details+='<p class="secondary">'+e(t('filled.displayUnassessed'))+'</p>';
 }
 const help=t('help.'+node.type);if(!help.startsWith('help.'))details+='<p class="secondary">'+e(help)+'</p>';
 if(node.externalSource){
  const source=node.externalSource,accept=source.source?.format==='ifc'?'.ifc':'.dwg,.dxf,.ifccad,.ifcx,.cbor';
  details+='<section class="external-source"><h3>'+e(t('externalSource'))+'</h3><p>'+e(t('externalSource.status.'+source.status))+'</p>'+(source.fileName?'<p>'+e(source.fileName)+'</p>':'')+'<label>'+e(t('externalSource.choose'))+'<input type="file" accept="'+e(accept)+'" data-external-source-id="'+e(source.id)+'" aria-label="'+e(t('externalSource.choose'))+'"></label><p class="secondary">'+e(t('externalSource.chooseHelp'))+'</p>'+(source.otherDrawing?'<p>'+e(t('externalSource.guidChanged'))+'</p>':'')+(source.diagnostics||[]).map(d=>'<p>'+e(d)+'</p>').join('')+renderExternalSourceChoices(source,language)+'</section>';
 }
 const fontRequests=model.fontSymbolReport?.entries.filter(request=>request.requestPath.startsWith(node.key+'#'))||[];
 if(fontRequests.length){
  details+='<h3>'+e(t('fontSymbol.title'))+'</h3>';
  for(const request of fontRequests)details+='<section class="font-symbol-request"><h4>'+e(t('fontSymbol.role.'+request.fontRole))+'</h4><dl class="properties-list"><div><dt>'+e(t('fontSymbol.requested'))+'</dt><dd>'+e(request.requestedName)+'</dd></div><div><dt>'+e(t('fontSymbol.status'))+'</dt><dd>'+e(t('fontSymbol.'+request.status))+'</dd></div>'+(request.usedName?'<div><dt>'+e(t('fontSymbol.used'))+'</dt><dd>'+e(request.usedName)+'</dd></div>':'')+'</dl>'+(request.reason?'<p class="secondary">'+e(request.reason)+'</p>':'')+'</section>';
  details+='<p class="secondary">'+e(t('fontSymbol.help'))+'</p>';
 }
  const {boundsAssessment:assessment,...stored}=node.values;
  if(node.workspaceChoices){
   if(stored['ifccad::paperCanvas']){
    stored['ifccad::paperCanvas']={currentUcs:null,activeContext:null,...stored['ifccad::paperCanvas']};
   }else{
    stored['ifccad::modelViewState']={currentModelUcs:null,activeModelWindow:null,...stored['ifccad::modelViewState']};
   }
  }
  details+=node.type==='group'?'<p class="secondary">'+e(t('group'))+'</p>':'<h3>'+e(t('storedValues'))+'</h3>';
  if(node.type!=='group')details+='<div class="inspector-fields" data-field-owner="'+e(node.key)+'">'+fields(stored,[],0,node.key)+'</div>';
  if(assessment){
   details+='<h3>'+e(t('boundsAssessment'))+'</h3><p class="secondary">'+e(t('boundsSummary',{quality:t(assessment.quality||'empty'),proof:t(assessment.enclosureVerified?'enclosureChecked':'enclosureNotChecked')}))+'</p>';
   if(assessment.polylineWidthReasons?.length)details+='<p class="secondary">'+e(t('width.partial'))+'</p>';
   for(const reason of new Set(assessment.linePatternReasons||[]))details+='<p class="secondary">'+e(t('linePatternReason.'+reason))+'</p>';
   details+='<div class="inspector-fields">'+fields(assessment,['boundsAssessment'],1,node.key)+'</div>';
  }
  details+=effectiveWidthPresentation(node.polylineWidths,language);
  const dimension=dimensionPresentation(node,model.format),computed=dimension?.derived;
  if(computed?.graphics)details+='<h3>'+e(t('dimension.field.graphics'))+'</h3><div class="inspector-fields">'+fields(computed.graphics,['derived','graphics'],0,node.key)+'</div>';
  if(computed){
   const raw=computed.rawMeasurement;
   details+='<h3>'+e(t('dimension.calculatedMeasurement'))+'</h3><p class="secondary">'+e(t('dimension.calculatedHelp'))+'</p>';
   const rawUnit=raw?.kind==='angle'?'rad':node.unit;
   if(raw)details+='<p>'+e(raw.value??raw.reason??t('unavailable'))+(rawUnit?' · '+e(rawUnit):'')+'</p>';
   details+='<h3>'+e(t('dimension.formattedLabel'))+'</h3>'+renderDimensionLabel(computed.label,language);
   if(computed.effectiveSettings)details+='<h3>'+e(t('dimension.effectiveSettings'))+'</h3><div class="inspector-fields">'+fields(computed.effectiveSettings,['derived','effectiveSettings'],0,node.key)+'</div>';
  }


 }
 if(node.storage){const s=node.storage;details+='<h3>'+e(t('storageLocation'))+'</h3><dl class="properties-list"><div><dt>Stream</dt><dd>'+jump('stream:'+s.stream,s.stream)+'</dd></div><div><dt>'+e(t('row'))+'</dt><dd>'+s.row+'</dd></div>'+(s.offset!==undefined?'<div><dt>'+e(t('range'))+'</dt><dd>'+s.offset+' / '+s.count+'</dd></div>':'')+'</dl>';}
 return {tree:treeHtml,details,more:false,collection};
}

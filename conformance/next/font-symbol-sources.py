"""Independent shared SHX source literals; no production writer is invoked."""
from copy import deepcopy
from pathlib import Path
import json
from literal_cbor import decode, encode

ROOT=Path(__file__).resolve().parent
NAME='font-symbol-source-requests'
binary=ROOT/'ifccad-cbor'
wire=ROOT/'ifccad'
base=decode((binary/'valid/empty.ifccad.cbor').read_bytes())
assert base[1]==13
base[2][2].pop(6,None)
base[2].pop(11,None)
base[2][2][17]=9007199254740994
base[2][29]=[
    {0:0,1:'missing.shx',2:{0:0,1:{0:'../project/missing.shx'}},3:{0:3,1:{}},4:r'..\project\missing.shx'},
    {0:9007199254740993,1:'missing.shx',2:{0:1,1:{0:'missing.shx'}},3:{0:3,1:{}},4:'missing.shx'},
]

def retire(base,manifest,entries):
    keep={c['file'] for c in entries}
    old=[c for c in manifest if Path(c['file']).name.startswith(NAME)]
    for case in old:
        if case['file'] in keep:continue
        for key in ['file','diagnostic']:
            if key not in case:continue
            p=(base/case[key]).resolve()
            assert p.is_relative_to(base.resolve())
            if p.is_file():p.unlink()
    return [c for c in manifest if not Path(c['file']).name.startswith(NAME)]+entries

cases=[(NAME,base,True,None)]
for suffix,value,valid,error in [
    ('null',None,False,'Malformed'),('wrong-type',1,False,'Malformed'),
    ('empty','',False,'InvalidDocument'),
    ('stale-spelling','other.shx',True,None),
    ('stale-directory-spelling','project/',True,None),
]:
    v=deepcopy(base);v[2][29][0][4]=value
    cases.append((NAME+'-'+suffix,v,valid,error))
v=deepcopy(base);v[2][29][0][5]='unknown'
cases.append((NAME+'-unknown',v,False,'Malformed'))
entries=[]
for name,value,valid,error in cases:
    filename=f'{"valid" if valid else "invalid"}/{name}.ifccad.cbor'
    (binary/filename).write_bytes(encode(value))
    (binary/(filename+'.diag')).write_text(repr(value)+'\n',encoding='utf-8')
    entry={'file':filename,'valid':valid,'diagnostic':filename+'.diag'}
    if error:entry['errorClass']=error
    entries.append(entry)
# Duplicate the spelling key on the actual source record, retaining the raw defect.
duplicate=deepcopy(base);duplicate[2][29][0]='__SHX_SOURCE_RECORD__'
record=dict(base[2][29][0]);body=encode(record)
assert body[0]==0xa5
body=bytes([0xa6])+body[1:]+encode(4)+encode('missing.shx')
payload=encode(duplicate)
filename=f'invalid/{NAME}-duplicate.ifccad.cbor'
(binary/filename).write_bytes(payload.replace(encode('__SHX_SOURCE_RECORD__'),body))
(binary/(filename+'.diag')).write_text('Source record: duplicate local key4 (CAD spelling).\n',encoding='utf-8')
entries.append({'file':filename,'valid':False,'diagnostic':filename+'.diag','errorClass':'Malformed'})
manifest=json.loads((binary/'cases.json').read_bytes())
manifest['cases']=retire(binary,manifest['cases'],entries)
(binary/'cases.json').write_text(json.dumps(manifest,indent=2)+'\n',encoding='utf-8')

graph=json.loads((wire/'valid/annotation-text.ifcx').read_bytes())
drawing=next(n for n in graph['data'] if n['path']=='/cad/d1')
drawing['attributes']['ifccad::drawing']['nextExternalSourceId']=9007199254740994
for identifier,locator,spelling in [
    (0,{'kind':'uriReference','uri':'../project/missing.shx'},r'..\project\missing.shx'),
    (9007199254740993,{'kind':'searchFileName','fileName':'missing.shx'},'missing.shx'),
]:
    path=f'/cad/d1/externalSource/{identifier}'
    drawing['children'][f'source{identifier}']=path
    graph['data'].append({'path':path,'attributes':{'ifccad::externalSource':{
        'name':'missing.shx','location':locator,'source':{'format':'shx'},'cadPathSpelling':spelling}}})
cases=[(NAME,graph,True)]
for suffix,value,valid in [('null',None,False),('wrong-type',1,False),('empty','',False),
                          ('stale-spelling','other.shx',True),('stale-directory-spelling','project/',True)]:
    v=deepcopy(graph);v['data'][-2]['attributes']['ifccad::externalSource']['cadPathSpelling']=value
    cases.append((NAME+'-'+suffix,v,valid))
v=deepcopy(graph);v['data'][-2]['attributes']['ifccad::externalSource']['unknown']=True
cases.append((NAME+'-unknown',v,False))
entries=[]
for name,value,valid in cases:
    filename=f'{"valid" if valid else "invalid"}/{name}.ifcx'
    (wire/filename).write_text(json.dumps(value,indent=2)+'\n',encoding='utf-8')
    entries.append({'file':filename,'valid':valid})
manifest=retire(wire,json.loads((wire/'cases.json').read_bytes()),entries)
(wire/'cases.json').write_text(json.dumps(manifest,indent=2)+'\n',encoding='utf-8')

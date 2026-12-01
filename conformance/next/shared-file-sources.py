"""Independent profile13 literals for shared file kinds and consumer bindings."""
from copy import deepcopy
from pathlib import Path
import json
from literal_cbor import decode, encode

ROOT = Path(__file__).resolve().parent
BINARY = ROOT / 'ifccad-cbor'
WIRE = ROOT / 'ifccad'
NAME = 'shared-file-consumers'

binary = decode((BINARY/'valid/empty.ifccad.cbor').read_bytes())
assert binary[1] == 13
binary[2][2].update({5:2,15:4,17:6})
wire = json.loads((ROOT.parents[1]/'tests/fixtures/ifccad/hello-cad.ifcx').read_bytes())
root = next(n for n in wire['data'] if 'ifccad::drawing' in n.get('attributes',{}))
prefix = root['path']
root['attributes']['ifccad::drawing'].update(nextTextStyleId=2,nextTableDataLinkId=4,nextExternalSourceId=6)

sources = [
    (1,'Shapes',1,'shared.shx',3,'shx',{}),
    (2,'Font',0,'../Fonts/face.ttf',4,'font',{}),
    (3,'Colour table',1,'proof.ctb',5,'ctb',{'sha256':'ab'*32}),
    (4,'Named table',0,'Plot/named.stb',6,'stb',{}),
    (5,'Workbook',0,'../Data/book.xlsx',7,'dataFile',{}),
]
binary[2][29]=[]
for ident,name,location,text,code,kind,metadata in sources:
    binary[2][29].append({0:ident,1:name,2:{0:location,1:{0:text}},3:{0:code,1:({0:metadata['sha256']} if metadata else {})}})
    path=f'{prefix}/externalSource/{ident}'
    root['children'][f'externalSource{ident}']=path
    value={'name':name,'location':({'kind':'uriReference','uri':text} if location==0 else {'kind':'searchFileName','fileName':text}),'source':{'format':kind,**metadata}}
    wire['data'].append({'path':path,'attributes':{'ifccad::externalSource':value}})

# A file-only primary request and independent Big Font role.
binary[2][12]=[{0:1,1:'File font',2:{0:{7:2,8:1}}}]
root['children']['textStyle1']=f'{prefix}/textStyle/1'
wire['data'].append({'path':f'{prefix}/textStyle/1','attributes':{'ifccad::textStyle':{'name':'File font','font':{'primarySource':f'{prefix}/externalSource/2','bigFontSource':f'{prefix}/externalSource/1'}}}})
binary[2][26]=[]
for ident in [1,2,3]:
    selection='Sheet!A1:B2' if ident==1 else ''
    connection="vendor://opaque?q=one!two; option='unchanged'"
    source={0:0,1:{0:5,1:selection}} if ident<3 else {0:1,1:{0:connection}}
    settings={0:f'Link {ident}',1:'AcExcel' if ident<3 else 'Vendor.Adapter',2:source,6:0,7:0,8:2,9:0,10:0,13:[],14:[]}
    binary[2][26].append({0:ident,1:settings})
    path=f'{prefix}/tableDataLink/{ident}'
    root['children'][f'tableDataLink{ident}']=path
    source={'kind':'file','source':f'{prefix}/externalSource/5','selection':selection} if ident<3 else {'kind':'adapterConnection','connection':connection}
    wire['data'].append({'path':path,'attributes':{'ifccad::tableDataLink':{'name':settings[0],'adapter':settings[1],'source':source,'options':0,'updateOptions':0,'pathOption':2,'statusFlags':0,'flags':0,'customData':[],'customTargets':[]}}})

cases=[(NAME,binary,wire,True,None)]
for suffix,code in [('font-role',3),('font-missing',999)]:
    b=deepcopy(binary);w=deepcopy(wire)
    b[2][12][0][2][0][7]=code
    next(n for n in w['data'] if n['path']==f'{prefix}/textStyle/1')['attributes']['ifccad::textStyle']['font']['primarySource']=f'{prefix}/externalSource/{code}'
    cases.append((f'{NAME}-{suffix}',b,w,False,'InvalidDocument'))
b=deepcopy(binary);w=deepcopy(wire);b[2][26][0][1][2][1][0]=1
next(n for n in w['data'] if n['path']==f'{prefix}/tableDataLink/1')['attributes']['ifccad::tableDataLink']['source']['source']=f'{prefix}/externalSource/1'
cases.append((NAME+'-table-role',b,w,False,'InvalidDocument'))
b=deepcopy(binary);w=deepcopy(wire);b[2][2][6]=1
next(n for n in w['data'] if n['path']==prefix)['attributes']['ifccad::drawing']['nextSymbolSourceId']=1
cases.append((NAME+'-retired-counter',b,w,False,'Malformed'))

# Saved leader-picture fonts use their own typed descriptor and field7/8.
b=decode((BINARY/'valid/leaders-family.ifccad.cbor').read_bytes())
b[2][2][17]=6;b[2][29]=deepcopy(binary[2][29])
text={0:[0.,0.,0.],1:[0.,0.,1.],2:[1.,0.,0.],3:'Bound picture',4:0,5:2.,6:1.,7:0.,8:1.,9:False,10:False,11:False,12:False,13:False,14:{0:'',1:'',2:'',7:2,8:1}}
owner=next(e[1][3][0] for e in b[2][5][5] if e[1][2]==18)
owner[8][2]=[{0:0,1:{0:{0:7,1:{0:text}}}}]
w=json.loads((WIRE/'valid/leaders-family.ifcx').read_bytes())
drawing=next(n for n in w['data'] if 'ifccad::drawing' in n.get('attributes',{}))
drawing['attributes']['ifccad::drawing']['nextExternalSourceId']=6
for n in wire['data']:
    if 'ifccad::externalSource' in n.get('attributes',{}):
        w['data'].append(deepcopy(n));drawing['children'][n['path'].rsplit('/',1)[1]+'FileSource']=n['path']
command=next(n for n in w['data'] if 'ifccad::leaderGraphicsCommand' in n.get('attributes',{}))
text_json={'position':[0.,0.,0.],'normal':[0.,0.,1.],'direction':[1.,0.,0.],'text':'Bound picture','processing':'interpreted','height':2.,'widthFactor':1.,'obliqueAngle':0.,'tracking':1.,'backwards':False,'upsideDown':False,'vertical':False,'underline':False,'overline':False,'font':{'family':'','fontFile':'','bigFontFile':'','primarySource':'/cad/d1/externalSource/2','bigFontSource':'/cad/d1/externalSource/1'}}
command['attributes']['ifccad::leaderGraphicsCommand']={'kind':'draw','value':{'primitive':{'kind':'text','value':{'text':text_json}}}}
cases.append((NAME+'-saved-font',b,w,True,None))
bad_b=deepcopy(b);bad_w=deepcopy(w)
next(e[1][3][0] for e in bad_b[2][5][5] if e[1][2]==18)[8][2][0][1][0][1][0][14][8]=2
next(n for n in bad_w['data'] if 'ifccad::leaderGraphicsCommand' in n.get('attributes',{}))['attributes']['ifccad::leaderGraphicsCommand']['value']['primitive']['value']['text']['font']['bigFontSource']='/cad/d1/externalSource/2'
cases.append((NAME+'-saved-font-role',bad_b,bad_w,False,'InvalidDocument'))

binary_entries=[];wire_entries=[]
for name,b,w,valid,error in cases:
    side='valid' if valid else 'invalid'
    file=f'{side}/{name}.ifccad.cbor'
    (BINARY/file).write_bytes(encode(b))
    (BINARY/(file+'.diag')).write_text(repr(b)+'\n',encoding='utf-8')
    entry={'file':file,'valid':valid,'diagnostic':file+'.diag'}
    if error:entry['errorClass']=error
    binary_entries.append(entry)
    file=f'{side}/{name}.ifcx'
    (WIRE/file).write_text(json.dumps(w,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
    wire_entries.append({'file':file,'valid':valid})
for folder,entries in [(BINARY,binary_entries),(WIRE,wire_entries)]:
    path=folder/'cases.json';manifest=json.loads(path.read_bytes())
    target=manifest['cases'] if isinstance(manifest,dict) else manifest
    target[:]=[entry for entry in target if NAME not in Path(entry['file']).name]+entries
    path.write_text(json.dumps(manifest,indent=2)+'\n',encoding='utf-8')

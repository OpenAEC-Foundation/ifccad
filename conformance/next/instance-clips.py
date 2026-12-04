"""Independent draft14 clip literals; never invoke a production encoder."""
from copy import deepcopy
from pathlib import Path
import json
from literal_cbor import decode, encode

ROOT = Path(__file__).resolve().parent
BINARY = ROOT / 'ifccad-cbor'
WIRE = ROOT / 'ifccad'
PREFIX = 'instance-clips-'
base = decode((BINARY / 'valid/xref-relative.ifccad.cbor').read_bytes())
wire = json.loads((WIRE / 'valid-xref-relative.ifcx').read_bytes())
frame = {0: [0., 0., 0.], 1: [1., 0., 0.], 2: [0., 1., 0.]}
clip = {0: {0: 0, 1: {0: {0: 0, 1: {0: [[0., 0.], [2., 1.]]}}}},
        1: {0: 0, 1: {0: frame}}}
jclip = {'boundary': {'type': 'regular', 'outline': {'type': 'rectangle', 'corners': [[0., 0.], [2., 1.]]}},
         'placement': {'type': 'rigid', 'placement': {'origin': frame[0], 'xAxis': frame[1], 'yAxis': frame[2]}}}

def pair():
    b, w = deepcopy(base), deepcopy(wire)
    b[2][5][5][0][1][3][0][4] = deepcopy(clip)
    next(n for n in w['data'] if 'ifccad::xref' in n.get('attributes', {}))['attributes']['ifccad::instanceClip'] = deepcopy(jclip)
    return b, w

def bc(b):
    return b[2][5][5][0][1][3][0][4]

def jc(w):
    return next(n for n in w['data'] if 'ifccad::xref' in n.get('attributes', {}))['attributes']['ifccad::instanceClip']

cases = [('rectangle', *pair(), True, None)]
b, w = pair()
bc(b)[0][1][0] = {0: 1, 1: {0: [[0., 0.], [2., 0.], [1., 1.], [2., 2.], [0., 2.]]}}
jc(w)['boundary']['outline'] = {'type': 'polygon', 'vertices': [[0., 0.], [2., 0.], [1., 1.], [2., 2.], [0., 2.]]}
bc(b).update({2: False, 3: 7., 4: -3.})
jc(w).update(enabled=False, frontClip=7., backClip=-3.)
transform = {0: [11., 13., 17.], 1: [2., 0., 0.], 2: [1., 4., 0.], 3: [0., 0., -2.]}
bc(b)[1] = {0: 1, 1: {0: {0: [{0: transform, 1: 1}]}}}
jc(w)['placement'] = {'type': 'affine', 'factors': [{'transform': dict(zip(['origin', 'uAxis', 'vAxis', 'wAxis'], transform.values())), 'operation': 'inverse'}]}
cases.append(('affine-disabled-depth', b, w, True, None))

for name, error in [('unknown-boundary', 'Malformed'), ('unknown-field', 'Malformed'), ('null-enabled', 'Malformed'), ('reversed-depths', 'InvalidDocument'), ('zero-rectangle', 'InvalidDocument')]:
    b, w = pair()
    if name == 'unknown-boundary':
        bc(b)[0][0] = 9
        jc(w)['boundary']['type'] = 'future'
    elif name == 'unknown-field':
        bc(b)[99] = 0
        jc(w)['unknown'] = 0
    elif name == 'null-enabled':
        bc(b)[2] = None
        jc(w)['enabled'] = None
    elif name == 'reversed-depths':
        bc(b).update({3: -2., 4: 0.})
        jc(w).update(frontClip=-2., backClip=0.)
    else:
        bc(b)[0][1][0][1][0][1][0] = 0.
        jc(w)['boundary']['outline']['corners'][1][0] = 0.
    cases.append((name, b, w, False, error))

binary_entries, wire_entries = [], []
for name, b, w, valid, error in cases:
    side = 'valid' if valid else 'invalid'
    file = f'{side}/{PREFIX}{name}.ifccad.cbor'
    (BINARY / file).parent.mkdir(exist_ok=True)
    (BINARY / file).write_bytes(encode(b))
    (BINARY / (file + '.diag')).write_text(repr(b) + '\n', encoding='utf-8')
    entry = {'file': file, 'valid': valid, 'diagnostic': file + '.diag'}
    if error:
        entry['errorClass'] = error
    binary_entries.append(entry)
    file = f'{side}/{PREFIX}{name}.ifcx'
    (WIRE / file).parent.mkdir(exist_ok=True)
    (WIRE / file).write_text(json.dumps(w, indent=2) + '\n', encoding='utf-8')
    wire_entries.append({'file': file, 'valid': valid})
for folder, entries in [(BINARY, binary_entries), (WIRE, wire_entries)]:
    path = folder / 'cases.json'
    manifest = json.loads(path.read_bytes())
    target = manifest['cases'] if isinstance(manifest, dict) else manifest
    target[:] = [entry for entry in target if PREFIX not in Path(entry['file']).name] + entries
    path.write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')

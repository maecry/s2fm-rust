"""Cut one animation (plus the node tree and joint list) out of a hero .glb into a small .glb fixture.

py -3 mkclip.py <hero.glb> <clip suffix> <out.glb>
"""
import json
import struct
import sys

src, clip, out = sys.argv[1:4]
b = open(src, 'rb').read()
n = struct.unpack_from('<I', b, 12)[0]
j = json.loads(b[20:20 + n])
bin_at = 20 + n + 8
blob = b[bin_at:bin_at + struct.unpack_from('<I', b, 20 + n)[0]]

anim = next(a for a in j['animations'] if a['name'].split('/')[-1] == clip)
data = bytearray()
accessors, views, remap = [], [], {}


def copy(i):
    if i in remap:
        return remap[i]
    a = dict(j['accessors'][i])
    v = j['bufferViews'][a['bufferView']]
    size = {'SCALAR': 1, 'VEC3': 3, 'VEC4': 4}[a['type']] * 4 * a['count']
    start = v.get('byteOffset', 0) + a.get('byteOffset', 0)
    assert 'byteStride' not in v and a['componentType'] == 5126
    views.append({'buffer': 0, 'byteOffset': len(data), 'byteLength': size})
    data.extend(blob[start:start + size])
    a['bufferView'] = len(views) - 1
    a.pop('byteOffset', None)
    accessors.append(a)
    remap[i] = len(accessors) - 1
    return remap[i]


samplers = []
for s in anim['samplers']:
    s = dict(s)
    s['input'], s['output'] = copy(s['input']), copy(s['output'])
    samplers.append(s)
nodes = [{k: v for k, v in nd.items() if k in ('name', 'children', 'translation', 'rotation', 'scale')} for nd in j['nodes']]
g = {
    'asset': {'version': '2.0', 'generator': 's2fm test fixture from ' + src.split('/')[-1]},
    'scene': 0,
    'scenes': [{'nodes': j['scenes'][0]['nodes'][:1]}],
    'nodes': nodes,
    'skins': [{'joints': j['skins'][0]['joints']}],
    'animations': [{'name': anim['name'], 'channels': anim['channels'], 'samplers': samplers}],
    'accessors': accessors,
    'bufferViews': views,
    'buffers': [{'byteLength': len(data)}],
}
js = json.dumps(g, separators=(',', ':')).encode()
js += b' ' * (-len(js) % 4)
data += b'\0' * (-len(data) % 4)
body = struct.pack('<II', len(js), 0x4E4F534A) + js + struct.pack('<II', len(data), 0x004E4942) + data
open(out, 'wb').write(struct.pack('<III', 0x46546C67, 2, 12 + len(body)) + body)
print(out, 12 + len(body), 'bytes', len(anim['channels']), 'channels')

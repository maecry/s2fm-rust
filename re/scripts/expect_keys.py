"""Independent expected output for `s2fm keys` after `s2fm bake` (not derived from the Rust code).

py -3 expect_keys.py <clip.glb> <animset> <at seconds> <bone>...
Rules: glTF local TRS; positions m -> inches (/0.0254); the root joint gets the Y-up -> Z-up
rotation C = (.5,.5,.5,.5) applied to both (checked: SFM's rest root_motion = C * glTF rest, and with C
the animated root_motion becomes identity with pelvis height on Z); quaternions are normalized in f32
as dmxconvert does on read.
"""
import json
import struct
import sys

f32 = lambda x: struct.unpack('<f', struct.pack('<f', x))[0]
path, animset, at, bones = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4:]
b = open(path, 'rb').read()
n = struct.unpack_from('<I', b, 12)[0]
j = json.loads(b[20:20 + n])
blob = b[20 + n + 8:]


def floats(i):
    a = j['accessors'][i]
    v = j['bufferViews'][a['bufferView']]
    k = {'SCALAR': 1, 'VEC3': 3, 'VEC4': 4}[a['type']]
    o = v.get('byteOffset', 0) + a.get('byteOffset', 0)
    vals = struct.unpack_from('<%df' % (k * a['count']), blob, o)
    return [vals[i:i + k] for i in range(0, len(vals), k)]


joints = set(j['skins'][0]['joints'])
parent = {c: p for p, nd in enumerate(j['nodes']) for c in nd.get('children', [])}
anim = j['animations'][0]


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)


def rotate(q, v):
    return qmul(qmul(q, (v[0], v[1], v[2], 0.0)), (-q[0], -q[1], -q[2], q[3]))[:3]


def normalize(q):
    q = [f32(x) for x in q]
    r2 = f32(f32(f32(f32(q[0] * q[0]) + f32(q[1] * q[1])) + f32(q[2] * q[2])) + f32(q[3] * q[3]))
    if r2 == 0:
        return q
    inv = f32(1.0 / f32(r2 ** 0.5))
    return [f32(x * inv) for x in q]


def ftext(x):
    s = '%.10f' % x
    return s.rstrip('0').rstrip('.')


C = (0.5, 0.5, 0.5, 0.5)
for bone in bones:
    node = next(i for i, nd in enumerate(j['nodes']) if nd.get('name') == bone)
    root = parent.get(node) not in joints
    for kind, path_ in (('position', 'translation'), ('orientation', 'rotation')):
        ch = next(c for c in anim['channels'] if c['target']['node'] == node and c['target']['path'] == path_)
        s = anim['samplers'][ch['sampler']]
        times, vals = [t[0] for t in floats(s['input'])], floats(s['output'])
        print(f'{animset} {bone} {kind}: {len(times)} keys')
        for t, v in zip(times, vals):
            ticks = round((at + t) * 10000)
            ts = '%s%d.%04d' % ('-' if ticks < 0 else '', abs(ticks) // 10000, abs(ticks) % 10000)
            if kind == 'position':
                v = [x / 0.0254 for x in v]
                if root:
                    v = rotate(C, v)
                v = [f32(x) for x in v]
            else:
                v = normalize(qmul(C, v) if root else v)
            print('  ' + ts + '  ' + ' '.join(ftext(x) for x in v))

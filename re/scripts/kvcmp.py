import re, sys, struct, uuid
kv = open(sys.argv[2], encoding='utf8').read()
toks = re.findall(r'"((?:[^"\\]|\\.)*)"|([{}\[\],])', kv[kv.index(chr(10)):])
toks = [a if b == '' else b for a, b in toks]; k = 0
names = {}
def elem(typ):
    global k
    assert toks[k] == '{'; k += 1; attrs = []; gid = None
    while toks[k] != '}':
        n, t = toks[k], toks[k+1]; k += 2
        if t == 'elementid': gid = toks[k]; k += 1; continue
        attrs.append(n)
        if toks[k] == '{': elem(t)
        elif toks[k] == '[':
            k += 1
            while toks[k] != ']':
                if toks[k] == ',': k += 1; continue
                if toks[k+1] == '{': k += 1; elem(toks[k-1])
                elif t == 'element_array': k += 2
                else: k += 1
            k += 1
        else: k += 1
    k += 1; names[gid] = (typ, attrs)
while k < len(toks): t = toks[k]; k += 1; elem(t)
print('kv elements', len(names))
b = open(sys.argv[1], 'rb').read(); p = b.index(b'\n\0') + 2
def i32():
    global p; v = struct.unpack_from('<i', b, p)[0]; p += 4; return v
def cstr():
    global p; e = b.index(b'\0', p); s = b[p:e].decode('utf8'); p = e + 1; return s
i32(); strs = [cstr() for _ in range(i32())]; els = []
for _ in range(i32()):
    t, nm = i32(), i32(); g = b[p:p+16]; p += 16; els.append((strs[t], nm, str(uuid.UUID(bytes_le=g))))
SZ = {2:4,3:4,4:1,7:4,8:4,9:8,10:12,11:16,12:12,13:16,14:64,15:8,16:1}
battrs = []
for ei in range(len(els)):
    a = []
    for _ in range(i32()):
        a.append(strs[i32()]); t = b[p]; p += 1
        if t in (1, 5): p += 4
        elif t == 6: n6 = i32(); p += n6
        elif t in SZ: p += SZ[t]
        else:
            n = i32(); bt = t - 32
            if bt == 5: [cstr() for _ in range(n)]
            elif bt == 1: p += 4 * n
            else: p += SZ[bt] * n
    battrs.append(a)
bad = 0
for i, (t, nm, g) in enumerate(els):
    kt, ka = names[g]
    ka2 = [x for x in ka if x != 'name']
    if kt != t or ka2 != battrs[i]:
        bad += 1
        if bad < 6: print(i, t, nm, 'kv:', ka[:6], 'bin:', battrs[i][:6])
print('bad', bad)
print('---')
for i in range(484, 500): print(i, els[i][0], 'kv:', names[els[i][2]][1][1:4], '| blk:', battrs[i][:3])
print('===')
from collections import Counter
print(Counter(names[g][0] for (t, nm, g) in els if not [x for x in names[g][1] if x != 'name']))
print([i for i,(t,nm,g) in enumerate(els) if not [x for x in names[g][1] if x != 'name']][:20])

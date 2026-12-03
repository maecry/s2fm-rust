import struct, sys, re, uuid
from collections import Counter
b = open(sys.argv[1], 'rb').read(); kv = open(sys.argv[2], encoding='utf8').read()
p = b.index(b'\n\0') + 2
def i32():
    global p; v = struct.unpack_from('<i', b, p)[0]; p += 4; return v
def cstr():
    global p; e = b.index(b'\0', p); s = b[p:e].decode('utf8'); p = e + 1; return s
i32(); strs = [cstr() for _ in range(i32())]
els = []
for _ in range(i32()):
    t, nm = i32(), i32(); g = b[p:p+16]; p += 16; els.append((strs[t], strs[nm], str(uuid.UUID(bytes_le=g))))
SZ = {2:4,3:4,4:1,7:4,8:4,9:8,10:12,11:16,12:12,13:16,14:64,15:8,16:1}
refs = Counter(); kids = [[] for _ in els]; attrlog = {}
for ei in range(len(els)):
    for _ in range(i32()):
        an = strs[i32()]; t = b[p]; p += 1; attrlog.setdefault(ei, []).append((an, t))
        if t == 1: v = i32(); refs[v] += 1; kids[ei].append(v) if v >= 0 else None
        elif t == 5: p += 4
        elif t == 6: n6 = i32(); p += n6
        elif t in SZ: p += SZ[t]
        else:
            n = i32(); bt = t - 32
            if bt == 5: [cstr() for _ in range(n)]
            elif bt == 1:
                for _ in range(n): v = i32(); refs[v] += 1; kids[ei].append(v)
            elif bt == 6: [ (lambda: None)() for _ in range(0)]
            else: p += SZ[bt] * n
ids_kv = re.findall(r'"id" "elementid" "([0-9a-f-]+)"', kv)
pos = {g: i for i, (_, _, g) in enumerate(els)}
print('kv order == binary order:', [pos[g] for g in ids_kv] == list(range(len(els))))
print('first mismatches', [(i, pos[g]) for i, g in enumerate(ids_kv) if pos[g] != i][:10])
top = re.findall(r'^"[A-Za-z]+"\n\{\n\t"id" "elementid" "([0-9a-f-]+)"', kv, re.M)
pred = [g for i, (_, _, g) in enumerate(els) if i == 0 or refs[i] != 1]
print('top', len(top), 'pred', len(pred), 'same', top == pred, 'sameset', set(top) == set(pred))
print('refcount of top:', Counter(refs[pos[g]] for g in top))
# who references refcount-1 top elements
topset = set(top); par = {}
p2 = 0
for m in re.finditer(r'"([A-Za-z_0-9 ]+)" "element" "([0-9a-f-]+)"|^(\t*)"element" "([0-9a-f-]+)"', kv, re.M):
    g = m.group(2) or m.group(4); par.setdefault(g, []).append(m.group(1) or 'ARRAY')
c = Counter()
for g in top:
    if refs[pos[g]] == 1: c[(els[pos[g]][0], tuple(par.get(g, ['?'])))] += 1
print(c.most_common(12))
c2 = Counter()
for i,(t,n,g) in enumerate(els):
    if refs[i]==1 and g not in topset: c2[(t, tuple(par.get(g,['inline'])))]+=1
print(c2.most_common(8))
g = next(g for g in top if refs[pos[g]] == 1 and els[pos[g]][0] == 'DmeChannel')
print(g, pos[g], els[pos[g]], [ (els[i][0], els[i][1]) for i,k in enumerate(kids) if pos[g] in k])
for m in re.finditer(g, kv): print(kv.count('\n', 0, m.start())+1, kv[kv.rfind('\n',0,m.start())+1:m.end()].strip())
ci = next(i for i,e in enumerate(els) if e[0]=='DmeChannelsClip')
print(ci, els[ci], kids[ci][:5], len(kids[ci]))
print(attrlog.get(2255)); print(attrlog.get(2254)); print(attrlog.get(2256))
print([(i, els[i][:2]) for i,a in attrlog.items() if any(n=="channels" for n,_ in a)]); print(sum(1 for i in range(len(els)) if i not in attrlog)); print(attrlog.get(0))
print("channels" in strs, [s for s in strs if "hannel" in s][:10]); print(Counter(len(attrlog.get(i,[])) for i in range(len(els))).most_common(5))
for i in [0,1,2,3,2254,2256,2276]: print(i, els[i][:2], [n for n,_ in attrlog.get(i,[])][:6])
for i in range(4,40): print(i, els[i][:2], [n for n,_ in attrlog.get(i,[])][:5])
sig = {}
for i,(t,n,g) in enumerate(els): sig.setdefault(t, Counter())[tuple(x for x,_ in attrlog.get(i,[]))[:2]] += 1
for t,c in sig.items():
    if len(c) > 1: print(t, c.most_common(4))
print([ (i, els[i][:2]) for i in range(len(els)) if els[i][0]=='DmeChannelsClip' or i in (2240,2241,2250)])
print('nm -1?', strs[-1][:30])
print('----')
for i in range(250, 300): print(i, els[i][:2], [n for n,_ in attrlog.get(i,[])][:4])
print('====')
maj = {t: c.most_common(1)[0][0] for t,c in sig.items()}
bad = [i for i,(t,n,g) in enumerate(els) if tuple(x for x,_ in attrlog.get(i,[]))[:2] != maj[t]]
f = [i for i in bad if els[i][0] != "DmElement"][0]
for i in range(f-3, f+8): print(i, els[i][:2], attrlog.get(i,[])[:9])

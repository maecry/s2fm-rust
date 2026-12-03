import struct, sys
b = open(sys.argv[1], 'rb').read()
p = b.index(b'\n\0') + 2
def i32():
    global p; v = struct.unpack_from('<i', b, p)[0]; p += 4; return v
def cstr():
    global p; e = b.index(b'\0', p); s = b[p:e].decode('utf8', 'replace'); p = e + 1; return s
print('prefix', i32())
n = i32(); strs = [cstr() for _ in range(n)]; print('strings', n, strs[:5])
ne = i32(); print('elements', ne)
els = []
for _ in range(ne):
    t, nm = i32(), i32(); g = b[p:p+16]; p += 16; els.append((strs[t], strs[nm]))
print(els[:4])
print('attr section at', p, b[p:p+64].hex())
SZ = {2:4,3:4,4:1,7:4,8:4,9:8,10:12,11:16,12:12,13:16,14:64,15:8,16:1}
from collections import Counter, defaultdict
seen = defaultdict(Counter)
def val(t):
    global p
    if t == 1: return i32()
    if t == 5: return strs[i32()]
    if t == 6: n = i32(); p += n; return n
    if t in SZ: v = b[p:p+SZ[t]]; p += SZ[t]; return v.hex()
    if t > 32:
        n = i32(); bt = t - 32
        if bt == 5: return [cstr() for _ in range(n)]
        if bt == 1: return [i32() for _ in range(n)]
        if bt == 6: return [val(6) for _ in range(n)]
        p += SZ[bt] * n; return n
    raise SystemExit(f'unknown type {t} at {p}')
for ei, (et, en) in enumerate(els):
    na = i32()
    for _ in range(na):
        nm = strs[i32()]; t = b[p]; p += 1
        v = val(t); seen[t][nm] += 1
        if ei < 3 or (seen[t][nm] == 1 and len(seen[t]) < 3): print(ei, et, nm, t, str(v)[:60])
print('end', p, len(b))
for t in sorted(seen): print(t, seen[t].most_common(4))

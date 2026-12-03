"""Test hypotheses for binary element order and string table order against a dmxconvert-written binary."""
import struct, sys, uuid
b = open(sys.argv[1], 'rb').read(); p = b.index(b'\n\0') + 2
def i32():
    global p; v = struct.unpack_from('<i', b, p)[0]; p += 4; return v
def cstr():
    global p; e = b.index(b'\0', p); s = b[p:e].decode('utf8'); p = e + 1; return s
i32(); strs = [cstr() for _ in range(i32())]; els = []
for _ in range(i32()):
    t, nm = i32(), i32(); g = b[p:p+16]; p += 16; els.append([strs[t], strs[nm] if nm >= 0 else None, g, []])
SZ = {2:4,3:4,4:1,7:4,8:4,9:8,10:12,11:16,12:12,13:16,14:64,15:8,16:1}
for e in els:
    for _ in range(i32()):
        nm = strs[i32()]; t = b[p]; p += 1
        if t == 1: v = i32(); e[3].append((nm, t, [v]))
        elif t == 5: e[3].append((nm, t, strs[i32()]))
        elif t == 6: n6 = i32(); p += n6; e[3].append((nm, t, None))
        elif t in SZ: p += SZ[t]; e[3].append((nm, t, None))
        else:
            c = i32(); bt = t - 32
            if bt == 5: e[3].append((nm, t, [cstr() for _ in range(c)]))
            elif bt == 1: e[3].append((nm, t, [i32() for _ in range(c)]))
            else: p += SZ[bt] * c; e[3].append((nm, t, None))
assert p == len(b)

def kids(i):
    return [v for (nm, t, val) in els[i][3] if t in (1, 33) for v in val if v >= 0]

def dfs_stack(mark_on_push):
    order, seen, stack = [], set(), [0]
    if mark_on_push: seen.add(0)
    while stack:
        i = stack.pop()
        if not mark_on_push:
            if i in seen: continue
            seen.add(i)
        order.append(i)
        for k in kids(i):
            if mark_on_push:
                if k in seen: continue
                seen.add(k)
            stack.append(k)
    return order

def dfs_rec():
    order, seen = [], set()
    def go(i):
        if i in seen: return
        seen.add(i); order.append(i)
        for k in kids(i): go(k)
    sys.setrecursionlimit(100000); go(0); return order

ident = list(range(len(els)))
for name, o in [('stack/pop', dfs_stack(False)), ('stack/push', dfs_stack(True)), ('recursive', dfs_rec())]:
    print(name, o == ident, len(o), next((k for k in range(min(len(o), len(ident))) if o[k] != ident[k]), None))

def table(name_pos, include_name_attr):
    out, seen = [], set()
    def add(s):
        if s is not None and s not in seen: seen.add(s); out.append(s)
    for t, nm, g, attrs in els:
        add(t); add(nm)
        al = list(reversed(attrs))
        if include_name_attr: al.append(('name', 5, None))
        for an, at, val in al:
            if name_pos == 'before': add(an)
            if at == 5: add(val)
            if at == 37: [add(x) for x in val]
            if name_pos == 'after': add(an)
    return out
for np_ in ('before', 'after'):
    for inc in (True, False):
        tb = table(np_, inc)
        k = next((k for k in range(min(len(tb), len(strs))) if tb[k] != strs[k]), None)
        print('strings', np_, inc, tb == strs, len(tb), len(strs), k, strs[k - 2:k + 3] if k else '', tb[k - 2:k + 3] if k else '')
o = dfs_stack(False)
print('pop order', [(k, els[k][0], els[k][1]) for k in o[14:22]])
print('ident    ', [(k, els[k][0], els[k][1]) for k in range(14, 22)])
for i in (15,):
    print(els[i][1], [(nm, t, val if t in (1,33) else '') for nm, t, val in els[i][3]])
for i in (11, 12, 13, 14): print(i, els[i][1], [(nm, val) for nm, t, val in els[i][3] if t in (1,33)])
def dfs_rev():
    order, seen = [], set()
    def go(i):
        if i in seen: return
        seen.add(i); order.append(i)
        for nm, t, val in reversed(els[i][3]):
            if t in (1, 33):
                for k in val:
                    if k >= 0: go(k)
    go(0); return order
o = dfs_rev(); print('rev-attr recursive', o == ident, len(o), next((k for k in range(len(o)) if o[k] != ident[k]), None))
p2 = b.index(b'\n\0') + 2 + 4

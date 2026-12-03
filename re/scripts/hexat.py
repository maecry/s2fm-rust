import struct, sys
b = open(sys.argv[1], 'rb').read(); p = b.index(b'\n\0') + 2
target = int(sys.argv[2])
def i32():
    global p; v = struct.unpack_from('<i', b, p)[0]; p += 4; return v
def cstr():
    global p; e = b.index(b'\0', p); s = b[p:e].decode('utf8'); p = e + 1; return s
i32(); strs = [cstr() for _ in range(i32())]; n = i32(); p += 24 * n
SZ = {2:4,3:4,4:1,7:4,8:4,9:8,10:12,11:16,12:12,13:16,14:64,15:8,16:1}
for ei in range(n):
    start = p
    for _ in range(i32()):
        nm = strs[i32()]; t = b[p]; p += 1; s = p
        if t in (1, 5): p += 4
        elif t == 6: n6 = i32(); p += n6
        elif t in SZ: p += SZ[t]
        else:
            c = i32(); bt = t - 32
            if bt == 5: [cstr() for _ in range(c)]
            elif bt == 1: p += 4 * c
            else: p += SZ[bt] * c
        if ei == target: print(nm, t, b[s:p].hex())
    if ei == target:
        print('next 48 bytes', b[p:p+48].hex()); break

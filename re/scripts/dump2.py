import idaapi, idautils, idc, ida_hexrays, ida_auto, os, re
ida_auto.auto_wait()
out = os.path.join(os.path.dirname(idc.get_idb_path()), "binser.c")
pat = re.compile(r"CDmSerializerBinary|Binary: Element|prefix element", re.I)
hits = set()
for s in idautils.Strings():
    if pat.search(str(s)):
        for x in idautils.XrefsTo(s.ea):
            fn = idaapi.get_func(x.frm)
            if fn: hits.add(fn.start_ea)
# callers one level up/down too
more = set()
for ea in hits:
    for x in idautils.XrefsTo(ea):
        fn = idaapi.get_func(x.frm)
        if fn: more.add(fn.start_ea)
    for item in idautils.FuncItems(ea):
        for x in idautils.CodeRefsFrom(item, 0):
            fn = idaapi.get_func(x)
            if fn and fn.start_ea == x: more.add(x)
ida_hexrays.init_hexrays_plugin()
with open(out, "w", encoding="utf8") as f:
    for ea in sorted(hits | more):
        f.write(f"\n// ==== {idc.get_func_name(ea)} @ {ea:x} {'HIT' if ea in hits else ''}\n")
        try: f.write(str(ida_hexrays.decompile(ea)))
        except Exception as e: f.write(f"// fail {e}\n")
idc.qexit(0)

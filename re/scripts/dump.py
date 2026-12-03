# Headless: dump strings and decompile functions that reference interesting strings.
import idaapi, idautils, idc, ida_hexrays, ida_auto, os, re
ida_auto.auto_wait()
out_dir = os.path.dirname(idc.get_idb_path())
name = os.path.basename(idc.get_input_file_path())
pat = re.compile(idc.ARGV[1] if len(idc.ARGV) > 1 else r"binary|keyvalues2|<!-- dmx", re.I)
with open(os.path.join(out_dir, name + ".strings.txt"), "w", encoding="utf8") as f:
    hits = set()
    for s in idautils.Strings():
        t = str(s)
        f.write(f"{s.ea:x}\t{t}\n")
        if pat.search(t):
            for x in idautils.XrefsTo(s.ea):
                fn = idaapi.get_func(x.frm)
                if fn: hits.add(fn.start_ea)
with open(os.path.join(out_dir, name + ".decomp.c"), "w", encoding="utf8") as f:
    ok = ida_hexrays.init_hexrays_plugin()
    for ea in sorted(hits):
        f.write(f"\n// ==== {idc.get_func_name(ea)} @ {ea:x}\n")
        try:
            f.write(str(ida_hexrays.decompile(ea)) if ok else "no hexrays\n")
        except Exception as e:
            f.write(f"// fail {e}\n")
idc.qexit(0)

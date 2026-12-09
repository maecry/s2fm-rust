"""Extract a cloth vertex map from a Source2Viewer CLI -b PHYS text dump.

Usage: python tools/export_cloth.py phys.txt cloak_vm ratking.cloth.json
Place the resulting file alongside the model GLB.
"""
import argparse
import json
from pathlib import Path
import re


def convert(text, vertex_map):
    text = text.replace("\r", "").split("m_pFeModel = ", 1)[1]

    def block(name):
        start = re.search(r"^\t\t" + name + r" =\s*\[", text, re.M)
        if not start:
            raise ValueError(f"missing physics array {name}")
        contents = text[start.end():]
        if contents.lstrip().startswith("]"):
            return ""
        end = re.search(r"^\t\t\]", contents, re.M)
        if not end:
            raise ValueError(f"unterminated physics array {name}")
        return contents[:end.start()]

    def entries(name):
        return re.findall(r"\{([^{}]+)\}", block(name))

    def field(entry, name):
        return re.search(r"\b" + name + r" = ([^\n]+)", entry)[1].strip()

    def numbers(s):
        return [float(v) for v in s.strip(" \t\n[],").split(",") if v.strip()]

    names = re.findall(r'"([^"]+)"', block("m_CtrlName"))
    rest = [numbers(v)[:3] for v in re.findall(r"\[([^\[\]]+)\]", block("m_InitPose"))]
    maps = {field(m, "sName").strip('"'): m for m in entries("m_VertexMaps")}
    m = maps[vertex_map]
    offset, base, count = [int(field(m, k)) for k in ("nMapOffset", "nVertexBase", "nVertexCount")]
    weights = numbers(block("m_VertexMapValues"))[offset:offset + count]
    selected = [base + k for k, w in enumerate(weights) if w > 0]
    index = {i: k for k, i in enumerate(selected)}
    parents = {int(field(b, "nCtrlChild")): int(field(b, "nCtrlParent")) for b in entries("m_CtrlOffsets")}
    nodes = []
    for i in selected:
        parent = i
        seen = set()
        while names[parent].startswith("$"):
            if parent in seen or parent not in parents:
                raise ValueError(f"control {names[i]} lacks a skeletal parent")
            seen.add(parent)
            parent = parents[parent]
        nodes.append({"joint": names[parent], "rest": rest[i]})

    rods = []
    for b in entries("m_Rods"):
        a, z = map(int, numbers(field(b, "nNode")))
        if a in index and z in index:
            rods.append({"ends": [index[a], index[z]], "limits": [float(field(b, k)) for k in ("flMinDist", "flMaxDist")],
                         "weight": float(field(b, "flWeight0")), "relaxation": float(field(b, "flRelaxationFactor"))})

    reverse = {int(field(b, "nBoneCtrl")): int(field(b, "nTargetNode")) for b in entries("m_ReverseOffsets")}
    outputs = []
    for b in entries("m_NodeBases"):
        i = int(field(b, "nNode"))
        if i in index and not names[i].startswith("$"):
            # Some rigs store joint positions directly in the simulated nodes.
            # Reverse-offset joints follow their specified target node instead.
            outputs.append({"joint": names[i], "anchor": index[reverse.get(i, i)],
                            "axes": [index[int(field(b, k))] for k in ("nNodeX0", "nNodeX1", "nNodeY0", "nNodeY1")]})

    anchors = []
    for b in entries("m_AnimStrayRadii"):
        a, z = map(int, numbers(field(b, "nNode")))
        if a == z and a in index and a not in reverse:
            anchors.append({"node": index[a], "radius": float(field(b, "flMaxDist")),
                            "relaxation": float(field(b, "flRelaxationFactor"))})
    if not nodes or not rods or not outputs:
        raise ValueError("vertex map lacks an independently solvable rod rig")
    data = dict(nodes=nodes, rods=rods, anchors=anchors, outputs=outputs)
    # Complete, undamped rod rigs can replay their own node history. Partial
    # maps (such as the cloak) also depend on nodes outside this export.
    if selected == list(range(len(rest))):
        integrators = entries("m_NodeIntegrator")
        if (len(integrators) == len(rest)
                and all(float(field(b, "flPointDamping")) == 0 for b in integrators)
                and re.search(r"\bm_nStaticNodes = 0\b", text)):
            data["motion"] = [
                [float(field(b, k)) for k in ("flGravity", "flAnimationForceAttraction", "flAnimationVertexAttraction")]
                for b in integrators
            ]
    return data


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dump", type=Path)
    parser.add_argument("vertex_map")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    raw = args.dump.read_bytes()
    source = raw.decode("utf-16" if raw.startswith((b"\xff\xfe", b"\xfe\xff")) else "utf-8-sig")
    args.output.write_text(json.dumps(convert(source, args.vertex_map), separators=(",", ":")), encoding="utf-8")

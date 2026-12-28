#!/usr/bin/env python3
"""Extract schema-level effect and shape metadata from the decompiled reference assets.

Input : reference/am-docs/decompiled_apk/assets/{effects,shapes}/*.xml  (community decompile of AM 5.0.273.1028425)
Output: engine/crates/rusone-core/data/effect_catalog.json
        engine/crates/rusone-core/data/shape_catalog.json

Only factual metadata is kept: ids, categories, parameter ids/types/defaults/ranges.
No shader source, no proprietary code, no localized strings.
"""
import json
import os
import re
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "reference", "am-docs", "decompiled_apk", "assets")
OUT = os.path.join(ROOT, "engine", "crates", "rusone-core", "data")

PARAM_TAGS = {
    "spinner", "slider", "switch", "color", "selector", "point", "xyz", "orient",
    "hue-disc", "float", "texture", "tip", "section", "group",
}


def params_of(root):
    out = []
    params_el = root.find("params")
    if params_el is None:
        return out
    for el in params_el:
        if el.tag in ("section", "group", "tip"):
            continue
        d = {"tag": el.tag, "id": el.get("id", "")}
        for k in ("default", "min", "max", "step", "type"):
            if el.get(k) is not None:
                d[k] = el.get(k)
        if el.tag == "selector":
            d["choices"] = [
                {"value": c.get("value", ""), "id": c.get("id", "")}
                for c in el.findall("choice")
            ]
        out.append(d)
    return out


def main():
    os.makedirs(OUT, exist_ok=True)
    effects = []
    eff_dir = os.path.join(ASSETS, "effects")
    for fn in sorted(os.listdir(eff_dir)):
        if not fn.endswith(".xml"):
            continue
        path = os.path.join(eff_dir, fn)
        try:
            root = ET.parse(path).getroot()
        except ET.ParseError as e:
            print("skip", fn, e, file=sys.stderr)
            continue
        if root.tag != "effect":
            continue
        effects.append({
            "file": fn,
            "id": root.get("id", ""),
            "name_key": root.get("name", ""),
            "category": root.get("category", ""),
            "tags": [t for t in (root.get("tags") or "").split(",") if t],
            "max_overdraw": root.get("max-overdraw", ""),
            "params": params_of(root),
        })

    shapes = []
    sh_dir = os.path.join(ASSETS, "shapes")
    for fn in sorted(os.listdir(sh_dir)):
        if not fn.endswith(".xml"):
            continue
        path = os.path.join(sh_dir, fn)
        try:
            root = ET.parse(path).getroot()
        except ET.ParseError as e:
            print("skip", fn, e, file=sys.stderr)
            continue
        sid = root.get("id", "")
        slug = sid.rsplit(".", 1)[-1]
        script = root.find("script")
        shapes.append({
            "file": fn,
            "id": sid,
            "slug": slug,
            "name_key": root.get("name", ""),
            "params": params_of(root),
            "has_script": script is not None,
        })

    with open(os.path.join(OUT, "effect_catalog.json"), "w", encoding="utf-8") as f:
        json.dump({"source": "decompiled AM 5.0.273.1028425 assets/effects/*.xml", "effects": effects}, f, indent=1)
    with open(os.path.join(OUT, "shape_catalog.json"), "w", encoding="utf-8") as f:
        json.dump({"source": "decompiled AM 5.0.273.1028425 assets/shapes/*.xml", "shapes": shapes}, f, indent=1)

    print(f"effects={len(effects)} shapes={len(shapes)}")
    cats = {}
    for e in effects:
        cats[e["category"] or "(none)"] = cats.get(e["category"] or "(none)", 0) + 1
    print("categories:", dict(sorted(cats.items())))


if __name__ == "__main__":
    main()

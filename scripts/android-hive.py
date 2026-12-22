import json
import re
import sys
import tomllib
import unicodedata
import xml.etree.ElementTree as ET
from pathlib import Path

ANDROID = "{http://schemas.android.com/apk/res/android}"
LEVELS = [5, 4, 3, 2, 1]
LANGUAGES = {
    "marathi": "MainLanguage",
    "hindi": "MainLanguage",
    "bangla": "BanglaLanguage",
    "asomiya": "AsomiyaLanguage",
    "gujarati": "GujaratiLanguage",
    "kannada": "KannadaLanguage",
    "malayalam": "MalayalamLanguage",
    "odia": "OdiaLanguage",
    "punjabi": "PunjabiLanguage",
    "telugu": "TeluguLanguage",
}
SPECIAL = {
    "@string/backspace": "bksp",
    "@string/space": "space",
    "@string/enter": "enter",
    "@string/emoji": "emoji",
}
OVERRIDES = {
    "marathi": {"51": "ऱ्य"},
    "hindi": {"51": "ऱ्य"},
    "asomiya": {"36": "শ্ৰ", "37": "ত্ৰ"},
    "malayalam": {"49": "഻"},
}
LATIN_BASE = 0.084218
SYMBOLS = {"71": "×", "66": "\""}


def fraction(value, default):
    return default if value is None else float(value.rstrip("%p")) / 100


def grid(path):
    root = ET.parse(path).getroot()
    key_h = fraction(root.get(ANDROID + "keyHeight"), 0)
    key_w = fraction(root.get(ANDROID + "keyWidth"), 0)
    gap_x = fraction(root.get(ANDROID + "horizontalGap") or root.get("horizontalGap"), 0)
    gap_y = fraction(root.get(ANDROID + "verticalGap") or root.get("verticalGap"), 0)
    slots, y = [], 0.0
    for row in root.iter("Row"):
        row_h = fraction(row.get(ANDROID + "keyHeight"), key_h)
        row_w = fraction(row.get(ANDROID + "keyWidth"), key_w)
        x = 0.0
        for key in row.iter("Key"):
            x += fraction(key.get(ANDROID + "horizontalGap"), gap_x)
            w = fraction(key.get(ANDROID + "keyWidth"), row_w)
            h = fraction(key.get(ANDROID + "keyHeight"), row_h)
            if h > 0:
                slots.append({"slot": key.get(ANDROID + "codes"), "x": x, "y": y, "w": w, "h": h})
            x += w
        y += row_h + gap_y
    return {"height": y, "slots": split_space(slots)}


def split_space(slots):
    row = sorted((s for s in slots if s["y"] == space_y(slots)), key=lambda s: s["x"])
    gap = common_gap(slots, row)
    first = row[0]
    left = [s["x"] + s["w"] for s in slots if s not in row and s["x"] < first["x"] and overlaps(s, first)]
    x = max([first["x"]] + [edge + gap for edge in left])
    end = row[-1]["x"] + row[-1]["w"]
    fixed = sum(s["w"] for s in row if s["slot"] != "@string/space")
    space_w = end - x - fixed - gap * (len(row) - 1)
    placed = []
    for s in row:
        slot = "@string/emoji" if s["slot"] == "@string/english" else s["slot"]
        w = space_w if slot == "@string/space" else s["w"]
        placed.append(dict(s, slot=slot, x=x, w=w))
        x += w + gap
    return [s for s in slots if s not in row] + placed


def space_y(slots):
    return next(s["y"] for s in slots if s["slot"] == "@string/space")


def overlaps(a, b):
    return a["y"] < b["y"] + b["h"] and b["y"] < a["y"] + a["h"]


def common_gap(slots, row):
    gaps = {}
    others = sorted((s for s in slots if s not in row), key=lambda s: (s["y"], s["x"]))
    for a, b in zip(others, others[1:]):
        if a["y"] == b["y"]:
            g = round(b["x"] - (a["x"] + a["w"]), 6)
            if g >= 0:
                gaps[g] = gaps.get(g, 0) + 1
    return max(gaps, key=gaps.get) if gaps else 0.0


def labels(java):
    text = java.read_text(encoding="utf-8")
    out = {}
    for block in text.split("new KeyAttr()")[1:]:
        code = re.search(r"\.\s*code\s*=\s*(\d+)\s*;", block)
        label = re.search(r'\.\s*label\s*=\s*"((?:[^"\\]|\\.)*)"', block)
        if code and label:
            out[code[1]] = unicodedata.normalize("NFC", json.loads('"' + label[1] + '"'))
    return out


def keys_of(layout, screen):
    table = layout.get("key", {})
    out = {}
    for entry in layout["screen"][screen]["keys"]:
        key_id = entry[1:] if entry.startswith("@") and len(entry) > 1 else entry
        spec = table.get(key_id, {})
        if spec.get("action") == "next_layout":
            continue
        out[key_id] = {spec.get("label"), key_id}
    return out


def symbols_screen(layout):
    named = [n for n, s in layout["screen"].items() if n != "main" and "keys" in s]
    return named[0]


def opener(layout, target):
    for key_id, spec in layout.get("key", {}).items():
        opens = spec.get("opens")
        screen = opens if isinstance(opens, str) else (opens or {}).get("screen")
        if screen == target:
            return key_id
    return None


def place(slots, keys, names, extra, report, where):
    out = {}
    for slot in slots:
        code = slot["slot"]
        found = extra.get(code) or SPECIAL.get(code)
        if found is None and code in names:
            label = names[code]
            for form in (label, label[1:]):
                found = found or next((k for k, forms in keys.items() if form and form in forms), None)
        if found is None or found not in keys or found in out.values():
            continue
        out[code] = found
    free = [s["slot"] for s in slots if s["slot"] not in out]
    for key_id in keys:
        if key_id not in out.values():
            if not free:
                report.append(f"{where}: key {key_id} has no slot")
                continue
            slot = free.pop(0)
            out[slot] = key_id
            report.append(f"{where}: key {key_id} placed in free slot {slot}")
    return dict(sorted(out.items(), key=lambda kv: order(slots, kv[0])))


def order(slots, code):
    return next(i for i, s in enumerate(slots) if s["slot"] == code)


def screen_openers(layout):
    found = {}
    for name, screen in layout["screen"].items():
        gen = screen.get("generate")
        if not gen:
            continue
        key_id = opener(layout, name)
        if "map" in gen and key_id:
            found.setdefault("121", key_id)
        elif "suffix" in gen and key_id:
            found.setdefault("52", key_id)
        elif "prefix" in gen and key_id:
            found.setdefault("53", key_id)
    return found


def main(old_repo, layouts_dir, out_path):
    old = Path(old_repo) / "app/src"
    hex_dir = old / "swarachakra/res/layout"
    grids = {}
    for screen in ("default", "symbols"):
        name = f"indic_{'main' if screen == 'default' else 'symbols'}_port_phone"
        grids[name] = [grid(hex_dir / f"hex_port_phone_main_{screen}_themea_{n}.xml") for n in LEVELS]
    latin = grid(old / "main/res/layout/port_english_default_themea.xml")
    grids["latin_port_phone"] = [latin]
    report, placement = [], {}
    for layout_id, java in LANGUAGES.items():
        layout = tomllib.loads((Path(layouts_dir) / f"{layout_id}.toml").read_text(encoding="utf-8"))
        names = labels(old / f"swarachakra/java/iit/android/language/{java}.java")
        symbols = symbols_screen(layout)
        extra = dict(screen_openers(layout))
        extra["@string/symbols"] = opener(layout, symbols)
        extra.update(OVERRIDES.get(layout_id, {}))
        main_slots = grids["indic_main_port_phone"][2]["slots"]
        sym_slots = grids["indic_symbols_port_phone"][2]["slots"]
        placement[layout_id] = {
            "main_grid": "indic_main",
            "symbols_grid": "indic_symbols",
            "symbols_screen": symbols,
            "main": place(main_slots, keys_of(layout, "main"), names, extra, report, f"{layout_id} main"),
            "symbols": place(sym_slots, keys_of(layout, symbols), names, {**SYMBOLS, "@string/symbols": extra["@string/symbols"]}, report, f"{layout_id} {symbols}"),
        }
    layout = tomllib.loads((Path(layouts_dir) / "latin.toml").read_text(encoding="utf-8"))
    order = [s["slot"] for s in latin["slots"]]
    lists = {n: [e[1:] if e.startswith("@") and len(e) > 1 else e for e in layout["screen"][n]["keys"]] for n in ("main", "symbols")}
    lists = {n: [k for k in keys if k != "globe"] for n, keys in lists.items()}
    placement["latin"] = {
        "main_grid": "latin",
        "symbols_grid": "latin",
        "symbols_screen": "symbols",
        "main": dict(zip(order, lists["main"])),
        "symbols": dict(zip(order, lists["symbols"])),
    }
    write(out_path, grids, placement)
    print("\n".join(report) or "all placed")


def number(v):
    return f"{round(v, 6):g}"


def quote(s):
    return json.dumps(s, ensure_ascii=False)


def write(out_path, grids, placement):
    lines = [
        "format_version = 1",
        "",
        "[chakra]",
        "radius_phone = 0.35",
        "radius_tablet = 0.25",
        "overflow = 0.5",
        "start_angle = 0.0",
        "",
        "[size]",
        "levels = 5",
        "default_level = 2",
        f"latin_base_key_height = {number(LATIN_BASE)}",
        "latin_key_heights = [0.075, 0.0819, 0.0904, 0.101, 0.1142]",
        "",
        "[wheel.malayalam]",
        'per_key = { "എ" = 15.0 }',
        "",
    ]
    for name, levels in grids.items():
        for g in levels:
            lines.append(f"[[grid.{name}]]")
            lines.append(f"height = {number(g['height'])}")
            lines.append("slots = [")
            for s in g["slots"]:
                lines.append(f"  {{ slot = {quote(s['slot'])}, x = {number(s['x'])}, y = {number(s['y'])}, w = {number(s['w'])}, h = {number(s['h'])} }},")
            lines.append("]")
            lines.append("")
    for layout_id, p in placement.items():
        lines.append(f"[placement.{layout_id}]")
        for k in ("main_grid", "symbols_grid", "symbols_screen"):
            lines.append(f"{k} = {quote(p[k])}")
        for k in ("main", "symbols"):
            pairs = ", ".join(f"{quote(slot)} = {quote(key)}" for slot, key in p[k].items())
            lines.append(f"{k} = {{ {pairs} }}")
        lines.append("")
    Path(out_path).write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main(*sys.argv[1:4])

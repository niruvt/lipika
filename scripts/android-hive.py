import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ANDROID = "{http://schemas.android.com/apk/res/android}"
LEVELS = [5, 4, 3, 2, 1]
ARROW_W = 0.06
COMPACT_ROWS = [0, 1, 2, 7, 8]
LATIN_BASE = 0.084218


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
        if slot == "@string/space":
            placed.append(dict(s, slot="@string/previous_layout", x=x, w=ARROW_W))
            x += ARROW_W + gap
            w = space_w - 2 * (ARROW_W + gap)
            placed.append(dict(s, slot=slot, x=x, w=w))
            x += w + gap
            placed.append(dict(s, slot="@string/next_layout", x=x, w=ARROW_W))
            x += ARROW_W + gap
            continue
        placed.append(dict(s, slot=slot, x=x, w=s["w"]))
        x += s["w"] + gap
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


def compact(g):
    ys = sorted({round(s["y"], 6) for s in g["slots"]})
    step = ys[1] - ys[0]
    moved = {ys[r]: ys[0] + i * step for i, r in enumerate(COMPACT_ROWS)}
    slots = [dict(s, y=moved[round(s["y"], 6)]) for s in g["slots"] if round(s["y"], 6) in moved]
    return {"height": g["height"] - (len(ys) - len(COMPACT_ROWS)) * step, "slots": slots}


def main(old_repo, out_path):
    old = Path(old_repo) / "app/src"
    hex_dir = old / "swarachakra/res/layout"
    grids = {}
    for screen in ("default", "symbols"):
        name = f"indic_{'main' if screen == 'default' else 'symbols'}_port_phone"
        grids[name] = [grid(hex_dir / f"hex_port_phone_main_{screen}_themea_{n}.xml") for n in LEVELS]
    grids["compact_port_phone"] = [compact(g) for g in grids["indic_main_port_phone"]]
    grids["latin_port_phone"] = [grid(old / "main/res/layout/port_english_default_themea.xml")]
    write(out_path, grids)


def number(v):
    return f"{round(v, 6):g}"


def quote(s):
    return json.dumps(s, ensure_ascii=False)


def write(out_path, grids):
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
    Path(out_path).write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main(*sys.argv[1:3])

import sys
from pathlib import Path

MARKS = {"Mn", "Mc", "Me"}


def ranges(path, prop):
    found = set()
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        fields = line.split("#")[0].split(";")
        if len(fields) < 2 or fields[1].strip() != prop:
            continue
        first, _, last = fields[0].strip().partition("..")
        found.update(range(int(first, 16), int(last or first, 16) + 1))
    return found


def main(unicode_data, derived_core, version, out):
    ignorable = ranges(derived_core, "Default_Ignorable_Code_Point")
    lines = [f"# Unicode {version} character names of marks and invisible characters"]
    for line in Path(unicode_data).read_text(encoding="utf-8").splitlines():
        code, name, category = line.split(";")[:3]
        cp = int(code, 16)
        if name.startswith("<") or not (category in MARKS or cp in ignorable):
            continue
        lines.append(f"{chr(cp)}\t{name}")
    Path(out).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(*sys.argv[1:5])

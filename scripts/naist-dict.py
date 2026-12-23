import gzip
import sys
from pathlib import Path

FUNCTIONAL_POS = {"助詞", "助動詞"}
FUNCTIONAL_SUB = {"接尾", "非自立"}


def hiragana(katakana):
    out = []
    for c in katakana:
        o = ord(c)
        if 0x30A1 <= o <= 0x30F6:
            out.append(chr(o - 0x60))
        elif c == "ー" or 0x3041 <= o <= 0x3096:
            out.append(c)
        else:
            return None
    return "".join(out)


def write(path, text):
    with gzip.GzipFile(path, "wb", mtime=0) as out:
        out.write(text.encode("utf-8"))


def main(source, target):
    source, target = Path(source), Path(target)
    rows = set()
    for line in (source / "naist-jdic.csv").read_bytes().decode("euc_jp").splitlines():
        fields = line.split(",")
        if len(fields) < 12 or fields[1] != fields[2]:
            continue
        reading = hiragana(fields[11])
        if not reading or not fields[0]:
            continue
        functional = fields[4] in FUNCTIONAL_POS or fields[5] in FUNCTIONAL_SUB
        rows.add((reading, int(fields[3]), fields[0], int(fields[1]), "f" if functional else "c"))
    lines = ["# chakra-lattice 1"]
    for reading, cost, surface, ident, kind in sorted(rows):
        lines.append(f"{reading}\t{surface}\t{ident}\t{cost}\t{kind}")
    write(target / "ja-naist-words.txt.gz", "\n".join(lines) + "\n")
    matrix = (source / "matrix.def").read_text(encoding="ascii").split("\n")
    rows_n, cols_n = (int(n) for n in matrix[0].split())
    table = [[0] * cols_n for _ in range(rows_n)]
    for line in matrix[1:]:
        if line.strip():
            right, left, cost = (int(n) for n in line.split())
            table[right][left] = cost
    out = [f"# chakra-matrix {rows_n} {cols_n}"] + [" ".join(map(str, row)) for row in table]
    write(target / "ja-naist-matrix.txt.gz", "\n".join(out) + "\n")
    print(len(rows), "words;", rows_n, "x", cols_n, "matrix")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: naist-dict.py <mecab-naist-jdic folder> <pack folder>")
    main(sys.argv[1], sys.argv[2])

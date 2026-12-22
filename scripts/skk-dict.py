import gzip
import sys

source, target = sys.argv[1], sys.argv[2]
raw = open(source, "rb").read()
text = raw.decode("euc_jis_2004")
header, rows, letters = [], [], set()
for line in text.splitlines():
    if line.startswith(";"):
        if not rows and "okuri-" not in line:
            header.append(line)
        continue
    if " /" not in line:
        continue
    reading, rest = line.split(" /", 1)
    if reading.isascii() or ">" in reading or "#" in reading or reading.startswith(">"):
        continue
    kept = []
    for c in rest.split("/"):
        c = c.split(";", 1)[0].strip()
        if c and not c.startswith("(") and c not in kept:
            kept.append(c)
    if not kept:
        continue
    if reading[-1].isascii():
        letters.add(reading[-1])
    rows.append(reading + " /" + "/".join(kept) + "/")
body = "\n".join(header + rows) + "\n"
with gzip.GzipFile(target, "wb", mtime=0) as out:
    out.write(body.encode("utf-8"))
print(len(rows), "entries; okurigana letters:", "".join(sorted(letters)))

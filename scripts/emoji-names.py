import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def read(path, names, keywords):
    if not Path(path).exists():
        return
    for node in ET.parse(path).getroot().iter("annotation"):
        emoji = node.get("cp")
        text = (node.text or "").strip()
        if not emoji or not text:
            continue
        if node.get("type") == "tts":
            names[emoji] = text
        else:
            keywords[emoji] = [k.strip() for k in text.split("|") if k.strip()]


def main(cldr_common, locale, out):
    names, keywords = {}, {}
    for folder in ("annotations", "annotationsDerived"):
        read(Path(cldr_common) / folder / f"{locale}.xml", names, keywords)
    lines = [f"# CLDR emoji names and keywords for {locale}"]
    for emoji in sorted(names):
        words = " | ".join(keywords.get(emoji, []))
        lines.append(f"{emoji}\t{names[emoji]}\t{words}")
    Path(out).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(*sys.argv[1:4])

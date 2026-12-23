import re
import subprocess
import sys
import tomllib
from pathlib import Path

NAME = re.compile(r"^[a-z]+(-[a-z]+)*(\.[a-z]+)?$")
STANDARD = re.compile(r"^(README|COPYING|LICENSE|LICENCE|MANIFEST|AUTHORS|NOTICE|CHANGELOG)([._-].*)?$")
SOURCE = "pack.toml"
IMPORTED = "imported"
FIRST_LINE = re.compile(r"^#\s*version\s*=\s*(\d+)\s*$")


def standard(name):
    return bool(STANDARD.match(name))


def file_version(path):
    if path.suffix == ".toml":
        try:
            value = tomllib.loads(path.read_text(encoding="utf-8")).get("version")
        except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
            return None, f"cannot be read as TOML ({error})"
        if isinstance(value, int) and not isinstance(value, bool):
            return value, None
        return None, "has no top-level version = N"
    try:
        first = path.read_text(encoding="utf-8").split("\n", 1)[0]
    except UnicodeDecodeError:
        return None, "is not text, so it cannot carry a version; put it under imported/"
    match = FIRST_LINE.match(first)
    if not match:
        return None, "has no first line # version = N"
    return int(match[1]), None


def read_source(folder, problems):
    path = folder / SOURCE
    if not path.is_file():
        problems.append(f"{folder.name}: no {SOURCE}")
        return None
    try:
        source = tomllib.loads(path.read_text(encoding="utf-8"))
    except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        problems.append(f"{folder.name}/{SOURCE}: cannot be read ({error})")
        return None
    if source.get("id") != folder.name:
        problems.append(f"{folder.name}/{SOURCE}: id is {source.get('id')!r}, but the folder is {folder.name!r}")
    if not isinstance(source.get("name"), str) or not source.get("name"):
        problems.append(f"{folder.name}/{SOURCE}: no name")
    version = source.get("version")
    if not isinstance(version, int) or isinstance(version, bool) or version < 1:
        problems.append(f"{folder.name}/{SOURCE}: version must be a whole number of at least 1")
        return None
    if not isinstance(source.get("licence"), str) or not source.get("licence"):
        problems.append(f"{folder.name}/{SOURCE}: no licence for the hand-written files")
    return source


def check_folder(folder):
    problems = []
    source = read_source(folder, problems)
    if source is None:
        return problems
    version = source["version"]
    for entry in sorted(folder.iterdir()):
        if entry.name == SOURCE or standard(entry.name):
            continue
        if entry.is_dir():
            if entry.name != IMPORTED:
                problems.append(f"{folder.name}/{entry.name}: only one folder, imported/, is allowed")
            continue
        if not NAME.match(entry.name):
            problems.append(f"{folder.name}/{entry.name}: hand-written names use lowercase letters and hyphens only (no capitals, digits, underscores or spaces)")
        found, why = file_version(entry)
        if why:
            problems.append(f"{folder.name}/{entry.name}: {why}")
        elif found != version:
            problems.append(f"{folder.name}/{entry.name}: version {found}, but pack.toml has {version}")
    listed = {}
    for item in source.get("imported", []):
        path = item.get("path") if isinstance(item, dict) else None
        if not isinstance(path, str) or not path:
            problems.append(f"{folder.name}/{SOURCE}: an [[imported]] entry has no path")
            continue
        if path in listed:
            problems.append(f"{folder.name}/{SOURCE}: {path} is listed twice")
        listed[path] = item
        for key in ("licence", "source"):
            if not isinstance(item.get(key), str) or not item.get(key):
                problems.append(f"{folder.name}/{SOURCE}: imported {path} has no {key}")
    present = set()
    imported = folder / IMPORTED
    if imported.is_dir():
        for entry in sorted(imported.iterdir()):
            if entry.is_dir():
                problems.append(f"{folder.name}/{IMPORTED}/{entry.name}: no folders inside imported/")
            else:
                present.add(entry.name)
    for name in sorted(present - set(listed)):
        problems.append(f"{folder.name}/{IMPORTED}/{name}: not listed in pack.toml")
    for name in sorted(set(listed) - present):
        problems.append(f"{folder.name}/{SOURCE}: lists {name}, which is not in imported/")
    hand = {e.name for e in folder.iterdir() if e.is_file() and e.name != SOURCE and not standard(e.name)}
    for name in sorted(hand & present):
        problems.append(f"{folder.name}: {name} is both hand-written and imported")
    return problems


def base_version(base, folder):
    shown = subprocess.run(["git", "show", f"{base}:{folder.as_posix()}/{SOURCE}"], capture_output=True)
    if shown.returncode != 0:
        return None
    try:
        return tomllib.loads(shown.stdout.decode("utf-8")).get("version")
    except (UnicodeDecodeError, tomllib.TOMLDecodeError):
        return None


def check_raised(base, folder, source):
    changed = subprocess.run(["git", "diff", "--quiet", base, "--", folder.as_posix()])
    if changed.returncode == 0:
        return []
    old = base_version(base, folder)
    if isinstance(old, int) and source["version"] <= old:
        return [f"{folder.name}: changed, but its version {source['version']} is not higher than {old} on the base branch"]
    return []


def folders(packs_dir):
    return sorted(p for p in Path(packs_dir).iterdir() if p.is_dir())


def check(packs_dir, base=None):
    problems = []
    for folder in folders(packs_dir):
        found = check_folder(folder)
        problems += found
        if base and not found:
            source = tomllib.loads((folder / SOURCE).read_text(encoding="utf-8"))
            problems += check_raised(base, folder, source)
    return problems


def main(args):
    if not args or len(args) not in (1, 3) or (len(args) == 3 and args[1] != "--base"):
        sys.exit("usage: pack-check.py <packs> [--base <git-ref>]")
    problems = check(args[0], args[2] if len(args) == 3 else None)
    for line in problems:
        print(f"pack-check: {line}")
    if problems:
        sys.exit(1)
    print("pack-check: all packs pass")


if __name__ == "__main__":
    main(sys.argv[1:])

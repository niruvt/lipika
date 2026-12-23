import hashlib
import html
import importlib.util
import json
import sys
import tomllib
import zipfile
from pathlib import Path

LAYOUT_FORMAT = 1
ZIP_TIME = (1980, 1, 1, 0, 0, 0)
STORED = (".gz", ".zip")
CHECKER = Path(__file__).with_name("pack-check.py")


def fail(message):
    sys.exit(f"pack-build: {message}")


def checker():
    spec = importlib.util.spec_from_file_location("pack_check", CHECKER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def gather(folder, source, check):
    files = {}
    for entry in sorted(folder.iterdir()):
        if entry.is_file() and entry.name != check.SOURCE and not check.standard(entry.name):
            files[entry.name] = (entry, source["licence"])
    for item in source.get("imported", []):
        files[item["path"]] = (folder / check.IMPORTED / item["path"], item["licence"])
    return files


def roles_of(folder, files):
    roles = {}
    for name, (path, _) in files.items():
        if path.parent != folder or not name.endswith(".toml"):
            continue
        root = tomllib.loads(path.read_text(encoding="utf-8"))
        layout = root.get("layout")
        if not isinstance(layout, dict):
            roles[name] = "placement"
            continue
        roles[name] = "layout"
        for source in layout.get("word_sources", []):
            roles[source["file"]] = "words"
        for source in (layout.get("conversion") or {}).get("sources", []):
            roles[source["file"]] = "conversion"
        affixes = root.get("inflection", {}).get("affixes")
        if affixes:
            roles[affixes] = "affixes"
    for name in files:
        if name.startswith("emoji-test"):
            roles[name] = "emoji_list"
        elif name.startswith("names-") and name.endswith(".tsv.gz"):
            roles[name] = "emoji_names"
    for name, role in roles.items():
        if name not in files:
            fail(f"{folder.name}: {name} ({role}) is named but missing")
    return {name: roles.get(name, "notice") for name in files}


def quote(text):
    return json.dumps(text, ensure_ascii=False)


def stage(packs_dir, out_dir):
    check = checker()
    problems = check.check(packs_dir)
    if problems:
        for line in problems:
            print(f"pack-check: {line}", file=sys.stderr)
        fail(f"{len(problems)} problem(s) found by the pack checker")
    for folder in check.folders(packs_dir):
        source = tomllib.loads((folder / check.SOURCE).read_text(encoding="utf-8"))
        files = gather(folder, source, check)
        roles = roles_of(folder, files)
        target = Path(out_dir) / folder.name
        target.mkdir(parents=True, exist_ok=True)
        lines = [
            f"id = {quote(folder.name)}",
            f"name = {quote(source['name'])}",
            f"version = {source['version']}",
            f"format = {LAYOUT_FORMAT}",
        ]
        for name in sorted(files):
            path, licence = files[name]
            data = path.read_bytes()
            (target / name).write_bytes(data)
            lines += [
                "",
                "[[file]]",
                f"path = {quote(name)}",
                f"role = {quote(roles[name])}",
                f"sha256 = {quote(hashlib.sha256(data).hexdigest())}",
                f"licence = {quote(licence)}",
            ]
        (target / "pack.toml").write_text("\n".join(lines) + "\n", encoding="utf-8")


def zip_all(staged, dist):
    Path(dist).mkdir(parents=True, exist_ok=True)
    for folder in sorted(p for p in Path(staged).iterdir() if p.is_dir()):
        if not (folder / "pack.sig").exists():
            fail(f"{folder.name}: not signed")
        manifest = tomllib.loads((folder / "pack.toml").read_text(encoding="utf-8"))
        names = ["pack.toml", "pack.sig"] + [f["path"] for f in manifest["file"]]
        with zipfile.ZipFile(Path(dist) / f"{folder.name}.lipika", "w") as archive:
            for name in names:
                info = zipfile.ZipInfo(name, ZIP_TIME)
                info.compress_type = zipfile.ZIP_STORED if name.endswith(STORED) else zipfile.ZIP_DEFLATED
                info.external_attr = 0o644 << 16
                archive.writestr(info, (folder / name).read_bytes())


def page(staged, dist, base_url):
    packs = []
    for folder in sorted(p for p in Path(staged).iterdir() if p.is_dir()):
        manifest = tomllib.loads((folder / "pack.toml").read_text(encoding="utf-8"))
        archive = Path(dist) / f"{folder.name}.lipika"
        licences = sorted({f["licence"] for f in manifest["file"]})
        packs.append({
            "id": manifest["id"],
            "name": manifest["name"],
            "version": manifest["version"],
            "size": archive.stat().st_size,
            "licences": licences,
            "url": f"{base_url.rstrip('/')}/{folder.name}.lipika",
        })
    rows = "\n".join(
        f'<tr data-id="{html.escape(p["id"])}" data-version="{p["version"]}">'
        f'<td>{html.escape(p["name"])}</td><td>{p["version"]}</td>'
        f'<td>{p["size"] / 1048576:.1f} MB</td><td>{html.escape(", ".join(p["licences"]))}</td>'
        f'<td><a href="{html.escape(p["url"])}" type="application/vnd.lipika.pack">Download</a>'
        f'<span class="state"></span></td></tr>'
        for p in packs
    )
    text = TEMPLATE.replace("{rows}", rows)
    (Path(dist) / "index.html").write_text(text, encoding="utf-8")
    (Path(dist) / "packs.json").write_text(json.dumps(packs, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")


TEMPLATE = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>lipika language packs</title>
<style>
body { font-family: system-ui, sans-serif; margin: 1.5rem auto; max-width: 48rem; padding: 0 1rem; color: #1b1b1b; }
table { border-collapse: collapse; width: 100%; }
th, td { text-align: left; padding: .6rem .5rem; border-bottom: 1px solid #ddd; }
td:first-child { font-size: 1.2rem; }
.state { margin-left: .6rem; font-size: .85rem; color: #555; }
.update .state { color: #b04a00; font-weight: 600; }
</style>
</head>
<body>
<h1>lipika language packs</h1>
<p>Download a pack and open it with lipika to add a language. Every pack is signed; the app installs only packs it can verify.</p>
<table>
<thead><tr><th>Language</th><th>Version</th><th>Size</th><th>Licences</th><th></th></tr></thead>
<tbody>
{rows}
</tbody>
</table>
<script>
const installed = new Map();
for (const item of (new URLSearchParams(location.search).get("installed") || "").split(",")) {
  const [id, version] = item.split(":");
  if (id && version) installed.set(id, Number(version));
}
for (const row of document.querySelectorAll("tr[data-id]")) {
  if (!installed.has(row.dataset.id)) continue;
  const newer = Number(row.dataset.version) > installed.get(row.dataset.id);
  row.classList.add(newer ? "update" : "current");
  row.querySelector(".state").textContent = newer ? "Update available" : "Installed";
}
</script>
</body>
</html>
"""


def main(args):
    commands = {"stage": (stage, 2), "zip": (zip_all, 2), "page": (page, 3)}
    if not args or args[0] not in commands or len(args) - 1 != commands[args[0]][1]:
        sys.exit("usage: pack-build.py stage <packs> <staged> | zip <staged> <dist> | page <staged> <dist> <download-url>")
    command, _ = commands[args[0]]
    command(*args[1:])


if __name__ == "__main__":
    main(sys.argv[1:])

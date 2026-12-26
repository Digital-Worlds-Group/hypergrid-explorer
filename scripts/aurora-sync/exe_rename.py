"""Exact exe/manifest renames for HGE after the Aurora sync. Byte-level, keeps line endings.
Usage: python exe_rename.py <repo>   (only touches tracked text files, prints what changed)"""
import re, subprocess, sys
repo = sys.argv[1]
files = subprocess.run(["git", "-C", repo, "ls-files"], capture_output=True, text=True, check=True).stdout.split("\n")
RULES = [
    # the Linux package's exe: scripts/hge-dlss-updater.sh, install.rs, package.rs keep the built name
    (re.compile(rb"^EXE=hge-viewer$", re.M), rb"EXE=HyperGridExplorer"),
    (re.compile(rb"(?<![\w-])hge-install\.json"), rb"hypergrid-install.json"),
    (re.compile(rb"(?<![\w-])hge-viewer\.exe"), rb"HyperGridExplorer.exe"),
    (re.compile(rb"((?:target[/\\](?:release|debug)|x64)[/\\])hge-viewer(?![\w./\\-])"), rb"\1HyperGridExplorer"),
]
SKIP_EXT = (".png", ".jpg", ".ico", ".icns", ".dic", ".aff", ".ttf", ".otf", ".bin", ".ktx2", ".wav", ".ogg", ".lock")
total = 0
for f in files:
    if not f or f.endswith(SKIP_EXT) or f.startswith("news/"):
        continue
    p = f"{repo}/{f}"
    try:
        data = open(p, "rb").read()
    except (FileNotFoundError, IsADirectoryError):
        continue
    if b"\0" in data[:8000]:
        continue
    new = data
    n = 0
    for rx, rep in RULES:
        new, k = rx.subn(rep, new)
        n += k
    if n:
        open(p, "wb").write(new)
        total += n
        print(f"{n:4d} {f}")
print("total", total)

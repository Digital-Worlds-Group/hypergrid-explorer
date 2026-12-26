"""Undo the CRLF that git archive added. Usage: python fix_eol.py <temp repo> <hge repo>
LF everywhere, except files whose source blob (HGE main, or Aurora 987cb7580 at the
un-renamed path) held raw CRLF: those are reported, and taken verbatim when the merged
text equals the source text ignoring line endings."""
import subprocess, sys
tmp, hge = sys.argv[1], sys.argv[2]

def blobs(repo, rev):
    names = subprocess.run(["git", "-C", repo, "ls-tree", "-r", rev, "--name-only"], capture_output=True, text=True, check=True).stdout.split("\n")
    return [n for n in names if n]

def reader(repo):
    p = subprocess.Popen(["git", "-C", repo, "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    def get(spec):
        p.stdin.write(spec.encode() + b"\n"); p.stdin.flush()
        hdr = p.stdout.readline().split()
        if hdr[-1] == b"missing":
            return None
        data = p.stdout.read(int(hdr[2])); p.stdout.read(1)
        return data
    return get

get = reader(hge)
src_crlf = {}
for rev, mapper in (("main", lambda n: n), ("987cb7580", lambda n: n.replace("aurora", "hge"))):
    for n in blobs(hge, rev):
        d = get(f"{rev}:{n}")
        if d and b"\0" not in d[:8000] and b"\r\n" in d:
            src_crlf.setdefault(mapper(n), d)

changed = kept = 0
for n in blobs(tmp, "HEAD"):
    path = f"{tmp}/{n}"
    try:
        data = open(path, "rb").read()
    except (FileNotFoundError, IsADirectoryError):
        continue
    if b"\0" in data[:8000] or b"\r\n" not in data:
        continue
    if n in src_crlf:
        src = src_crlf[n]
        if src.replace(b"\r\n", b"\n") == data.replace(b"\r\n", b"\n"):
            if src != data:
                open(path, "wb").write(src)
            kept += 1
        else:
            print("CHECK", n)
        continue
    open(path, "wb").write(data.replace(b"\r\n", b"\n"))
    changed += 1
print("lf", changed, "crlf-kept", kept)

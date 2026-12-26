"""Rename an Aurora Viewer source tree to HyperGrid Explorer (HGE), in place.

Usage: python hge_rename.py <tree>

Paths: every path component containing "aurora" gets it replaced by "hge" (crates/aurora-x -> crates/hge-x,
ui/x/aurora.rs -> hge.rs, blender/aurora_live -> hge_live).
Text: Aurora Viewer -> HyperGrid Explorer, AURORA -> HGE, AuroraX/::Aurora -> HgeX/::Hge, other Aurora -> HGE,
aurora -> hge; Aurora's web site -> ours. Kept on purpose: links to Aurora's GitHub (issues, the wgpu fork, raw
files), the GPL attribution files and history files listed in KEEP_FILES, spelling dictionaries, binaries.
"""
import os, re, sys

KEEP_FILES = {
    'NOTICE.md', 'TRADEMARKS.md', 'LICENSE', 'THIRD-PARTY-LICENSES.md', 'TASKS.md', 'docs/TASKS_ARCHIVE.md',
    'docs/legacy-settings.csv', 'crates/hge-version/src/brand.rs', 'crates/hge-viewer/src/ui/about/notice.rs',
    'crates/hge-viewer/src/links.rs', 'crates/hge-viewer/assets/dictionaries/README.md',
}
KEEP_DIRS = ('news/',)
KEEP_EXT = ('.dic', '.aff')
TEXT_EXT = {'.rs', '.toml', '.md', '.ftl', '.wgsl', '.yml', '.yaml', '.json', '.ps1', '.sh', '.cmd', '.bat', '.py',
            '.txt', '.csv', '.html', '.css', '.js', '.ts', '.xml', '.plist', '.desktop', '.in', '.cfg', '.ini', '.lock',
            '.svg', '.wxs', '.nsi', '.iss', '.rc', '.manifest', '.metainfo', '.glsl', '.hlsl', '.c', '.h', '.cpp',
            '.m', '.mm', '.lsl', '.mel', '.lua', '.applescript', '.reg', '.nix', '.service', '.swift', '.kt', '.java', '.gradle', '.ron', '.tmpl', '.template', '.example', '.sql', ''}

PROTECT = [r'https?://github\.com/Aurora-Viewer/[^\s)\]"\'>`]*', r'github\.com/Aurora-Viewer/[A-Za-z0-9_.-]+',
           r'https?://raw\.githubusercontent\.com/Aurora-Viewer/[^\s)\]"\'>`]*', r'Aurora-Viewer/wgpu',
           r'Aurora-Viewer/Aurora-Viewer']
PRE = [(re.compile(r'(--repo |repos/)Aurora-Viewer/Aurora-Viewer'), lambda m: m.group(1) + 'Digital-Worlds-Group/hypergrid-explorer')]
PROT_RX = re.compile('|'.join('(?:%s)' % p for p in PROTECT), re.I)  # GitHub names are case-blind

SUBS = [
    (re.compile(r'feedback\.aurora-viewer\.org'), 'feedback.hypergridexplorer.com'),
    (re.compile(r'(?:www\.)?aurora-viewer\.org'), 'hypergridexplorer.com'),
    (re.compile(r'auroraviewer\.com'), 'hypergridexplorer.com'),
    (re.compile(r'AuroraViewer'), 'HyperGridExplorer'),
    (re.compile(r'Aurora Viewer'), 'HyperGrid Explorer'),
    (re.compile(r'Aurora-Viewer'), 'HyperGrid-Explorer'),
    (re.compile(r'AURORA'), 'HGE'),
    (re.compile(r'(?m)^([ \t]+)Aurora(?=[ \t]*(?:,|\(|\{|=|$))'), r'\1Hge'),  # an enum variant: its uses become ::Hge
    (re.compile(r'(?<=::)Aurora\b'), 'Hge'),
    (re.compile(r'\bAurora(?=::)'), 'Hge'),
    (re.compile(r'Aurora(?=[A-Z0-9_])'), 'Hge'),
    (re.compile(r'(?<=[a-z0-9])Aurora'), 'Hge'),
    (re.compile(r'Aurora'), 'HGE'),
    (re.compile(r'aurora'), 'hge'),
]


def rename_text(s):
    for rx, rep in PRE:
        s = rx.sub(rep, s)
    out, last = [], 0
    for m in PROT_RX.finditer(s):
        out.append(sub_all(s[last:m.start()]))
        out.append(m.group(0))
        last = m.end()
    out.append(sub_all(s[last:]))
    return ''.join(out)


def sub_all(s):
    for rx, rep in SUBS:
        s = rx.sub(rep, s)
    return s


def main(root):
    root = os.path.abspath(root)
    # 1. paths, deepest first
    for d, dirs, files in os.walk(root, topdown=False):
        if '.git' in d.split(os.sep):
            continue
        for n in files + dirs:
            if 'aurora' in n.lower() and n != '.git':
                new = re.sub('aurora', 'hge', re.sub('Aurora', 'Hge', re.sub('AURORA', 'HGE', n)))
                os.rename(os.path.join(d, n), os.path.join(d, new))
    # 2. contents
    changed = 0
    for d, dirs, files in os.walk(root):
        if '.git' in dirs:
            dirs.remove('.git')
        for n in files:
            p = os.path.join(d, n)
            rel = os.path.relpath(p, root).replace(os.sep, '/')
            if rel in KEEP_FILES or rel.startswith(KEEP_DIRS) or n.endswith(KEEP_EXT):
                continue
            ext = os.path.splitext(n)[1].lower()
            if ext not in TEXT_EXT:
                continue
            with open(p, 'rb') as f:
                b = f.read()
            if b'\0' in b[:8192]:
                continue
            try:
                s = b.decode('utf-8')
            except UnicodeDecodeError:
                continue
            if 'urora' not in s and 'URORA' not in s:
                continue
            t = rename_text(s)
            if t != s:
                with open(p, 'wb') as f:
                    f.write(t.encode('utf-8'))
                changed += 1
    print('files changed:', changed)


if __name__ == '__main__':
    main(sys.argv[1])

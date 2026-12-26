"""resolve.py <file> <block#> <mode> [textfile]: mode ours|theirs|both|theirsours|text (text from textfile)."""
import re, sys
f, n, mode = sys.argv[1], int(sys.argv[2]), sys.argv[3]
s = open(f, encoding='utf-8', newline='').read()
rx = re.compile(r'^<<<<<<< [^\n]*\n(.*?)^=======\r?\n(.*?)^>>>>>>> [^\n]*\n', re.S | re.M)
blocks = list(rx.finditer(s))
m = blocks[n - 1]
ours, theirs = m.group(1), m.group(2)
if mode == 'ours':
    rep = ours
elif mode == 'theirs':
    rep = theirs
elif mode == 'both':
    rep = ours + theirs
elif mode == 'theirsours':
    rep = theirs + ours
else:
    rep = open(sys.argv[4], encoding='utf-8').read().replace('\r\n', '\n')
    if '\r\n' in s:
        rep = rep.replace('\n', '\r\n')
s = s[:m.start()] + rep + s[m.end():]
open(f, 'w', encoding='utf-8', newline='').write(s)
print(f, 'block', n, mode, 'left:', len(blocks) - 1)

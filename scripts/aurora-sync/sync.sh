#!/usr/bin/env bash
# Start an Aurora -> HyperGrid Explorer sync as a three-way merge in a scratch repo.
#
#   scripts/aurora-sync/sync.sh <work dir> [aurora commit]   (default: Aurora main)
#
# base   = Aurora at the commit in .github/aurora-sync.txt, renamed to HGE names
# ours   = HGE main
# theirs = Aurora at the new commit, renamed the same way
# Then `git merge --no-commit theirs` on ours; resolve the conflicts with
# resolve.py, run exe_rename.py, check, and turn the result into a merge commit
# in the HGE repo (see README.md).
set -euo pipefail
# add -f: a tracked file can match .gitignore (crates/hge-net/lindenlab.pem matches *.pem)
here=$(cd "$(dirname "$0")" && pwd)
hge=$(cd "$here/../.." && pwd)
work=$1
upstream=https://github.com/Aurora-Viewer/Aurora-Viewer
old=$(tr -d ' \r\n' < "$hge/.github/aurora-sync.txt")

git -C "$hge" fetch -q "$upstream" main
new=${2:-$(git -C "$hge" rev-parse FETCH_HEAD)}
new=$(git -C "$hge" rev-parse "$new^{commit}")
echo "Aurora $old -> $new ($(git -C "$hge" rev-list --count "$old..$new") commits)"

mkdir -p "$work"
repo="$work/repo"
rm -rf "$repo"
git init -q "$repo"
git -C "$repo" config core.autocrlf false
git -C "$repo" config merge.renameLimit 20000
git -C "$repo" config user.name sync
git -C "$repo" config user.email sync@local

snapshot() { # <rev in hge repo> <branch> <rename?> [parent branch]
    if [ -n "${4:-}" ]; then git -C "$repo" checkout -q -b "$2" "$4"; else git -C "$repo" checkout -q --orphan "$2"; fi
    git -C "$repo" rm -rq --ignore-unmatch . ; git -C "$repo" clean -fdxq
    git -C "$hge" -c core.autocrlf=false archive "$1" | tar -x -C "$repo"
    git -C "$repo" add -A -f .
    if [ "$3" = yes ]; then
        python -I "$here/hge_rename.py" "$repo"
        git -C "$repo" add -A -f .
        python -I "$here/exe_rename.py" "$repo" >/dev/null
        git -C "$repo" add -A -f .
    fi
    git -C "$repo" commit -qm "$2 ($1)"
}
snapshot "$old" base yes
snapshot "$new" theirs yes base
snapshot main ours no base
git -C "$repo" merge --no-commit theirs || true
echo "$new" > "$work/new-commit.txt"
echo "Merge started in $repo; conflicts:"
git -C "$repo" diff --name-only --diff-filter=U

# Aurora sync kit

HyperGrid Explorer (HGE) is a fork of [Aurora Viewer](https://github.com/Aurora-Viewer/Aurora-Viewer).
These scripts bring HGE up to a newer Aurora commit while keeping our own
changes (names, branding, 8192 m regions, terrain and avatar loading, water
fix).

The last Aurora commit HGE has is in `.github/aurora-sync.txt`. The
**Aurora watch** workflow (`.github/workflows/aurora-watch.yml`) checks
Aurora four times a day and keeps one open issue, labeled `aurora-sync`,
listing every Aurora commit we don't have yet. It only reports: it never
changes the code.

## Rules

- Bug fixes that apply to HGE can be taken without asking.
- New features need the owner's OK.
- Never take Aurora `9da8ba15d` or anything else that undoes our
  draw-distance terrain loading.

## Doing a sync

Needs Git Bash and Python 3. All Rust building happens on GitHub CI.

1. `scripts/aurora-sync/sync.sh E:/hge-sync [aurora commit]`
   - Builds a scratch repo with three snapshots:
     - `base`: the Aurora commit we last synced;
     - `theirs`: the new Aurora commit;
     - `ours`: HGE main.
   - Both Aurora snapshots go through `hge_rename.py` and then
     `exe_rename.py`, so they use HGE names.
   - Starts `git merge --no-commit theirs` and lists the conflicts.
2. Resolve each conflict:
   - `python resolve.py <file> <block number> ours|theirs|both|theirsours`, or `text <text file>` to put that file's text in its place
   - Keep our branding, the "avatar" wording, and the HGE features listed
     above. Take Aurora's code everywhere else.
3. Run these checks:
   - `git grep -n -E "^(<<<<<<<|>>>>>>>)"` finds nothing.
   - `git grep -n -i aurora` matches only the attribution files kept on
     purpose (`KEEP_FILES` in `hge_rename.py`).
   - `cargo fmt --all` has been run: the shorter names let rustfmt join lines
     and re-sort the imports, and CI fails on any formatting difference.
   - Links to Aurora's repository are checked by hand:
     `git grep -n "Aurora-Viewer/Aurora-Viewer" -- . ":!*.md"`. Keep the attribution
     ones (`brand.rs`, `links.rs`, credits, release-note fixtures), Aurora's
     ffmpeg pack (`ffmpeg-pack.sh`) and its runner hook. Point anything that
     downloads, clones or reports to `Digital-Worlds-Group/hypergrid-explorer`.
     Examples: the DLSS updaters, `hge-tools.sh`, `SECURITY.md`, the issue
     template's security link.
   - Byte tags that must stay 16 bytes long (`*b"...!!!"`) still have 16
     bytes.
4. Commit in the scratch repo. Then, in the HGE repo, make a real merge
   commit with HGE main and the Aurora commit as its two parents, so
   `git log` shows the fork point:

   ```
   git fetch <scratch repo> HEAD
   git commit-tree <scratch tree> -p main -p <aurora commit> -m "Sync with Aurora …"
   ```

   Before you push, put the new Aurora commit in
   `.github/aurora-sync.txt`.
5. Push a `sync/aurora-<date>` branch and open a pull request. Let CI build
   it, fix what CI reports, and merge when it passes.

## Files

| File | What it does |
|---|---|
| `sync.sh` | Steps 1 and 2: builds the scratch repo and starts the merge. |
| `hge_rename.py` | Renames an Aurora tree to HGE names: paths, crate names, text. |
| `exe_rename.py` | Renames the executable and install manifest: `HyperGridExplorer.exe` and `hypergrid-install.json`. |
| `resolve.py` | Resolves one conflict block. |
| `fix_eol.py` | Turns Windows line endings back into Unix ones. Use it only if a snapshot was extracted with `core.autocrlf=true`. |

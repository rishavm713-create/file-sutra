# Roadmap, 2026-12-12 (no rewrite)

Keep the current shape: scan makes a plan, the page shows it, `apply` carries out only that plan, a journal
allows Undo. Fix inside it. Each step gets a test in `test_sorter.py` first. A Rust port is being written
separately and was not reviewed; apply the same rules and tests to it before it ships.

## P0: before telling more people to install
0. Stop moving files on launch: restore the click and confirm before Organise (as in commit e1209f0).
1. Never pre-tick a keeper; never tick all members of a copy group. Tick nothing in a folder with a project file.
2. Pre-tick caches only from a short allow-list; everything else in `~/Library/Caches` starts unticked.
   Never offer model or environment caches (huggingface, llama.cpp, torch, pypoetry).
3. Sensitive names and types (id_rsa, credentials, .env, .p8, .key, .jks, wallet, recovery codes): never
   listed or moved.
4. Approval: open the "Safe to delete" list before the button works, or start unticked with "Tick suggested".
5. Journal the intention **before** each move and mark it done after. Read history line by line and skip
   bad lines. Put the Desktop log write inside error handling.
6. Undo: drop entries whose Trash copy no longer exists, say so, and move on to older steps.

## P1: correctness
7. Re-check just before moving: kept copy still exists and matches; size and change time unchanged.
8. Fix case-only rename; make the target name reservation safe.
9. Apply the project check to the chosen folder; add `.als`, `.blend`, `.flp`, `pyvenv.cfg`, `node_modules`.
   List duplicates outside Downloads/Desktop under "Review", not "Safe to delete".
10. A lock around scan/sort/undo; answer every error as JSON; clear message when the port is busy.
11. Report folders that could not be read. Refuse cross-disk moves, or copy with attributes and verify.

## P2: speed (measure with `benchmarks/BASELINE.md`)
12. One `os.scandir` pass that keeps size and time, instead of repeated `stat` calls.
13. In `auto`, reuse the first walk and its hashes for Downloads/Desktop (they are read twice now).
14. Cache full hashes by (path, size, change time).
15. Page: show long lists in pages, make real thumbnails or cap file size, stop redrawing when idle
    (index.html:138, 176).

## P3: product
16. Protected-folder screen and action history in the page.
17. Tagged releases, checksum in installers, history stored in the user's app-data folder.
18. Then disk map and size/type filters. No uninstaller or AI until P0-P1 are done.

## Split the code only when touching it
If `sorter.py` keeps growing, move rules (what may be offered or ticked) into one module with its own tests.
That is the only refactor needed now.

# Safety audit: File Sutra (Python), 2026-12-12

Scope: `sorter.py`, `index.html`, `test_sorter.py`. The Rust port was not reviewed.
"Proven" = reproduced on made-up files in a temp folder. "Read" = found by reading only.
`python3 test_sorter.py` prints PASS; it covers none of the problems below.

## Requirements

| Requirement | Verdict |
|---|---|
| Scanning never changes files | Met (plan, whole_storage, report only read; tests check it) |
| Nothing moves on launch | **Not met.** Opening the app scans, then moves loose Downloads/Desktop files with no click (index.html:236-243, 304) |
| No deletion without per-item approval | **Not met** |
| Models, repos, dependencies, credentials, creative assets never auto-offered | **Not met** |
| Metadata preserved | Met for same-disk moves; not guaranteed across disks |
| Recovery from failures | **Weak** |

Why per-item approval is not met: items start ticked (sorter.py:361-363), the list is inside a closed
panel (index.html:41), and one "Free up" button plus a count-and-size confirm moves them all
(index.html:260-264). Nobody has to see any item. Items go to a Trash, not permanent deletion.

Note: commit e1209f0 made launch read-only; fb39565 reverted it during this audit. README.md:55 states the
auto-organise on purpose. It conflicts with the requirement, so the owner must pick one.

## Critical
0. **Launching the app moves files**, including the credential files in item 4, after a 1.2 s pause and no
   confirm. Undo exists. index.html:236-243. Read (server side `apply` proven by tests).
1. **Every copy of an installer or unfinished download is pre-ticked, keeper included.** Two identical
   `.dmg` files in Downloads: both ticked, while one says "Keeping <the other>". sorter.py:223-224, 361-363. Proven.
2. **Media beside a Premiere/After Effects/Resolve project is still pre-ticked as a duplicate.** The project
   guard only cancels moves, not Trash. sorter.py:349-353, 362. Proven (`Desktop/footage.mp4`).
3. **Every non-Apple folder over 10 MB in `~/Library/Caches` is pre-ticked.** Proven for `huggingface`,
   `llama.cpp` (downloaded models), `pypoetry` (holds virtual environments), `ms-playwright` (browsers).
   sorter.py:292-300, 361. `~/.ollama` and `~/.cache/huggingface` are hidden folders and are not offered. Proven.
4. **Credentials are moved and listed.** `id_rsa`, `credentials.json`, `.p8`, `.key` (filed as "Slides"),
   `.jks`, `wallet.dat` in Downloads are offered for Organise. sorter.py:38, 61-62, 149. Proven.

## High
5. **Undo record can be lost.** The file is moved first, recorded second (sorter.py:399-402). Disk full or
   an unwritable history folder leaves a moved file with no record. Proven. A crash in between does the same (read).
6. **Unwritable Desktop aborts a clean-up half way.** The text log write is outside the `try`
   (sorter.py:490-491). One file was trashed, then the run raised. Proven.
7. **One bad history line breaks all history and Undo** (sorter.py:393, 500-501). Proven. A stray
   `.jsonl` name without two dashes would also crash (read).
8. **Undo gets stuck.** After the Trash is emptied, the newest step can never finish, stays newest, and
   "Undo last clean-up" never reaches older steps (sorter.py:511-533). Proven.
9. **Duplicates outside safe places appear under "Safe to delete"** (unticked): copies in a music project
   without a known project file, and inside a Python virtual environment (index.html:85, sorter.py:56-57,
   131-133). Proven. Ableton, Blender, FL Studio projects and `pyvenv.cfg` are not recognised.
10. **The chosen folder itself is not checked for being a project** unless it has `.git`: a folder with
    `package.json` gets its `package.json` and `main.py` moved (sorter.py:102, 141, 221). Proven.
11. **Plan is not re-checked before moving.** The kept copy may be gone, so the last copy is trashed
    (proven). Same-size edits pass (only size compared, sorter.py:482). Folders are not re-checked (read).
12. **Case-only rename adds a number:** `holiday.JPG` becomes `holiday 2.jpg` on a normal Mac disk
    (sorter.py:369-374, 427-428). Proven.

## Medium / low (read)
- Moving across disks falls back to copy then delete: Python does not carry Mac tags/extended attributes or
  creation date, and a failed copy can leave a partial file that is not recorded (sorter.py:399).
- `free_name` checks, then moves; a file created in between can be overwritten (sorter.py:369-399).
- Any local user or program can load `/`, read the token and move files (sorter.py:605-621). Web pages
  cannot (Host check and token).
- Two requests at once share `Handler.items` with no lock (sorter.py:585-648).
- Unexpected request bodies raise errors that are not caught (sorter.py:623, 657). Port 8770 busy = traceback (709).
- Folders macOS refuses to open are skipped silently (sorter.py:139); the user is not told.
- Windows: folder junctions may be followed on older Python (sorter.py:139, 236-244). Not tested.
- Undo removes an empty folder named like a category even if it existed before (sorter.py:526-529).
- Undo history lives inside the app folder (sorter.py:25); deleting or moving the app loses it.
- Install runs the latest `main` with no checksum or version pin (install.sh, install.ps1).
- `undo.json` (246 temp-folder paths, no personal ones) is committed to the public repo. Remove it.

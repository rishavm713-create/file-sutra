# File Sorter

Tidies a folder, a pendrive, an SSD or a hard disk on your Mac. It shows the whole plan first,
moves nothing until you say yes, and draws your files flying into their folders.

No AI, no account, no upload. Plain Python, nothing to install beyond Python 3.

## Use it

```bash
git clone https://github.com/rishavm713-create/file-sorter
```
```bash
python3 file-sorter/sorter.py
```

A page opens in your browser. Tick folders or drives, press **Show me the plan**, read it,
then press **Yes, do this**. Try it on sample files first with `python3 sorter.py --demo`.

## What it does

- Sorts loose files into Photos, Screenshots, Invoices, Videos, PDFs, Documents and more.
- Finds exact copies (same size, then SHA-256). Similar names do not count.
- Sends copies, and anything you tick, to the Trash on the same disk. Nothing is deleted for good.
- Lists your biggest files and old installers. They stay unless you tick them.
- Keeps both files when two have the same name (adds a number).
- Writes every move to `cleanup-log-….txt` on your Desktop, and can undo the last sort.
- Leaves projects (git, Premiere, After Effects and the like), apps and photo libraries alone.
- Skips files that are only in iCloud, so nothing gets downloaded.

Space comes back only after you empty the Trash (with the drive still connected).

## Limits

- Mac only.
- Sorts by file type and name. It does not look inside your photos.
- Subfolders are checked for copies if you ask, but never rearranged.
- NTFS (Windows format) drives are read-only on a Mac, so they cannot be sorted.
- Moving a file that another app links to (for example video in an editing project) breaks the link.
  Check the plan before you say yes, and keep a backup of anything important.

Idea inspired by [kairothq/claude-photo-sorter](https://github.com/kairothq/claude-photo-sorter).
The code here is written separately.

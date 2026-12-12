# Tidyfly

**Watch your files fly into their folders.**

Tidies a folder, a pendrive, an SSD or a hard disk on Mac or Windows. It shows the whole plan first,
moves nothing until you say yes, and draws your files flying into their folders.

![Demo](docs/demo.gif)

[Video (MP4)](docs/demo.mp4), recorded on made-up sample files.

No AI, no account, no upload. Plain Python, nothing to install beyond Python 3.

## Install in one command

Mac (Terminal):

```bash
curl -fsSL https://raw.githubusercontent.com/rishavm713-create/tidyfly/main/install.sh | bash
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/rishavm713-create/tidyfly/main/install.ps1 | iex
```

This puts Tidyfly in a `Tidyfly` folder in your home folder and opens it. You need Python 3.

## You stay in control

- Nothing moves until you press **Clean up** and confirm.
- Only clearly safe things start ticked. Untick anything, or add it to the protected list.
- Untick any file you want left where it is.
- Nothing is ever deleted for good.
- Empty folders are listed, and removed only if you tick them.
- **Protected folders:** add any folder or file and Tidyfly never lists or moves it.
- **Past sorts:** every sort is kept in a history, and you can undo any of them.

## Use it

Press **Scan**. Tidyfly checks your whole storage, ticks only what is clearly safe (caches, and leftovers
and copies in Downloads and Desktop), and plans how to organise those two folders. Press **Clean up** and
confirm. System files are never touched, and everything goes to the Trash, so it can be undone.

```bash
git clone https://github.com/rishavm713-create/tidyfly
```
```bash
python3 tidyfly/sorter.py
```

On Windows you can also double-click `Open Tidyfly.bat`. On a Mac, double-click
`Open Tidyfly.command`.

## What it does

- Sorts loose files into Photos, Screenshots, Invoices, Videos, PDFs, Documents and more.
- Finds exact copies (same size, then SHA-256). Similar names do not count.
- Removes copies, and anything you tick, without deleting for good: on a Mac they go to the Trash;
  on Windows they go to a `Tidyfly Trash` folder on the same drive (USB drives have no Recycle Bin).
  Check it, then delete it yourself.
- Lists your biggest files and old installers. They stay unless you tick them.
- Keeps both files when two have the same name (adds a number).
- Writes every move to `cleanup-log-….txt` on your Desktop, and can undo any past sort.
- Leaves projects (git, Premiere, After Effects and the like), apps and photo libraries alone.
- Skips files that are only in iCloud, so nothing gets downloaded.

Space comes back only after you empty the Trash (with the drive still connected).

## Google Drive and Google Photos

- **Google Drive (Mac):** install the Drive desktop app and tick **My Drive**. Online-only files are
  moved by name but never opened or downloaded, so copies among them are not detected. Removed files
  go to `My Drive/Tidyfly Trash`. Changes show up online and on your other devices.
- **Google Photos:** download with [Google Takeout](https://takeout.google.com), unzip into one folder
  and sort that. Your online library is not changed.

## Caches and Claude storage

**Scan whole storage** checks your files and other drives (never system files), sorts what it finds
into **Safe to delete** and **Check first**, and moves nothing. It includes app caches over 10 MB (temp files on Windows), and the space
Claude uses: chat logs older than 30 days and its caches. Nothing is ticked for you. Removing a chat means you cannot resume it. Memory, settings
and skills are never listed. Storage on claude.ai itself is not touched.

Speed: planning 20,000 small files took about 1.5 seconds on an Apple silicon Mac. USB drives and
big videos are slower, because the drive has to be read.

## Limits

- Windows is covered by automatic tests of the file logic; the screen has only been tried on a Mac.
- Sorts by file type and name. It does not look inside your photos.
- Subfolders are checked for copies if you ask, but never rearranged.
- NTFS (Windows format) drives are read-only on a Mac: sort those on Windows.
- Moving a file that another app links to (for example video in an editing project) breaks the link.
  Check the plan before you say yes, and keep a backup of anything important.

Idea inspired by [kairothq/claude-photo-sorter](https://github.com/kairothq/claude-photo-sorter).
The code here is written separately.

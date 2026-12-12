<p align="center">
  <img src="docs/icon.png?v=3" alt="File Sutra logo" width="140">
</p>

<h1 align="center">File Sutra</h1>

<p align="center">
  <b>Every file, in its place.</b><br>
  A free file organizer and disk cleaner for Mac and Windows.<br>
  Open it, and your messy folders sort and rename themselves.
</p>

<p align="center">
  <a href="https://github.com/rishavm713-create/file-sutra/actions/workflows/test.yml"><img src="https://github.com/rishavm713-create/file-sutra/actions/workflows/test.yml/badge.svg" alt="Tests on macOS and Windows"></a>
  <a href="https://github.com/rishavm713-create/file-sutra/releases/latest"><img src="https://img.shields.io/github/v/release/rishavm713-create/file-sutra?color=4f9dff" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/macOS%20%7C%20Windows-111114" alt="macOS and Windows">
  <a href="https://claude.com/claude-code"><img src="https://img.shields.io/badge/made%20with-Claude%20Code-d97757" alt="Made with Claude Code"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-34c759" alt="MIT licence"></a>
</p>

<p align="center">
  <a href="https://rishavm713-create.github.io/file-sutra/"><b>Website</b></a> ·
  <a href="#install">Install</a> ·
  <a href="#what-it-does">Features</a> ·
  <a href="#what-it-never-touches">Safety</a> ·
  <a href="#questions">Questions</a>
</p>

<p align="center">
  <img src="docs/demo.gif" alt="Loose files flying into folders by type" width="900">
</p>

## Install

One command downloads it, installs it as a normal app and opens it.

**Mac** (Terminal)

```bash
curl -fsSL https://raw.githubusercontent.com/rishavm713-create/file-sutra/main/install.sh | bash
```

**Windows** (PowerShell)

```powershell
irm https://raw.githubusercontent.com/rishavm713-create/file-sutra/main/install.ps1 | iex
```

After that, open **File Sutra** from Applications or the Start menu. No account, no Python, no AI agent.

> [!IMPORTANT]
> It starts working as soon as it opens: loose files are moved into folders and messy names are tidied.
> **Undo** puts them back.

## New in 1.5: it knows where things belong

When a newer version is out, the version number in the top right corner becomes **Update**. Press it: no reinstall steps. (A Mac may ask for Full Disk Access again afterwards.)

On a Mac, the first screen asks for **Full Disk Access** once. That one switch covers your folders, external drives and Claude storage.

- **Series and films** get their own folders inside Movies or Videos (`S01E02` names; large 1080p files).
- **Books, resumes, invoices, IDs and certificates** are grouped inside Documents.
- **Photos, videos, music and documents** move from Downloads and Desktop to their home folders.
- **Instant search:** results as you type, filtered by type, with a preview button. Press Enter on a Mac to search inside documents.

Folders you made yourself are left as they are, and Undo puts everything back.

## What it does

| | |
|---|---|
| 🗂 **Organises** | Loose files in Downloads, Desktop, Documents, Pictures, Videos, Music and at the top of other drives go into folders by type, in the same place. No folder is made for just one or two files. |
| ✏️ **Renames** | Cleans messy names and dates screenshots and camera photos. |
| 🔍 **Finds real duplicates** | Same size, then SHA-256. A similar name is never enough, and one copy is always kept. |
| 🧹 **Frees space** | Lists caches, old installers, unfinished downloads and copies, each with a reason. |
| 🎬 **Respects creative work** | PSDs go to Design. Beside a Premiere, After Effects or Resolve project, footage, images and audio stay put so links do not break. |
| 💾 **Any drive** | Pendrives, SSDs and hard disks are included. |
| 🔒 **Private** | Everything happens on your computer. Nothing is uploaded. |

## What it never touches

- System files, apps and photo libraries.
- Folders you made: only loose files are moved.
- Code projects.
- Password files, keys and certificates.
- Your Trash decision: nothing goes there until you confirm, and File Sutra never deletes for good.

Keep a backup of anything important. Cloud-synced folders sync the changes to your other devices.

## For coding agents

File Sutra needs no AI. If you want advice from Claude Code, Codex or another agent, it can read a report that changes nothing:

```bash
/Applications/"File Sutra.app"/Contents/MacOS/filesutra --report
```

```powershell
& "$HOME\FileSutra\filesutra.exe" --report
```

The report holds file names and paths, so read it before you share it.

## Questions

**When do I get the space back?** After you empty the Trash. On Windows, removed items wait in a `File Sutra Trash` folder.

**Why did a folder stay unsorted?** It may hold a code or video project, or it is a folder you made.

**Is Windows tested?** The file logic is tested on every change. The Windows app has not yet been tried on a real PC.

## Build it yourself

```bash
cargo test
cargo run --release -- --demo   # sample files only
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md). Bugs and ideas are welcome in [Issues](https://github.com/rishavm713-create/file-sutra/issues).

If File Sutra helped you, a ⭐ helps other people find it.

## Credits

Similar-photo cleanup follows the idea of [gpic](https://github.com/viktomas/gpic) by viktomas (MIT).

Inspired by [kairothq/claude-photo-sorter](https://github.com/kairothq/claude-photo-sorter); the linked-web look takes cues from [claude-obsidian](https://github.com/AgriciDaniel/claude-obsidian). The code is written separately, under the MIT licence.

---

<p align="center">
  A <a href="https://rishavm713-create.github.io/sutra-intelligence-site/">SUTRA INTELLIGENCE</a> product · Created by <a href="https://github.com/rishavm713-create">Rishav Mishra</a><br>
  <a href="https://rishavm713-create.github.io/">Portfolio</a> · <a href="https://rishavm713-create.github.io/token-zombie/">Token Zombie</a> · <a href="https://editsutra.github.io/">EditSutra</a>
</p>

## Credits

Event folders for photos and videos follow [filecluster](https://github.com/izikeros/filecluster) by izikeros (MIT), rewritten in Rust.

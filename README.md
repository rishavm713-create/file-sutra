<p align="center"><img src="docs/cover.png" alt="File Sutra: one scan, a clean computer" width="100%"></p>

<p align="center">
  <a href="https://github.com/rishavm713-create/file-sutra/actions"><img src="https://github.com/rishavm713-create/file-sutra/actions/workflows/test.yml/badge.svg" alt="Tests on macOS and Windows"></a>
  <img src="https://img.shields.io/badge/macOS%20%7C%20Windows-111114" alt="macOS and Windows">
  <img src="https://img.shields.io/badge/no%20cloud%2C%20no%20account-0071e3" alt="No cloud, no account">
  <img src="https://img.shields.io/badge/license-MIT-34c759" alt="MIT licence">
</p>

<p align="center"><b>Open it and it scans by itself. Nothing moves until you say so.</b></p>

<p align="center"><img src="docs/demo.gif" alt="Files flying into their folders" width="800"></p>

## Install

**Mac** (Terminal)

```bash
curl -fsSL https://raw.githubusercontent.com/rishavm713-create/file-sutra/main/install.sh | bash
```

**Windows** (PowerShell)

```powershell
irm https://raw.githubusercontent.com/rishavm713-create/file-sutra/main/install.ps1 | iex
```

You need [Python 3](https://www.python.org/downloads/). Nothing else is installed.

## Use it with a coding agent

Works with **Claude Code, OpenAI Codex, ChatGPT agents that can run commands, Cursor and Gemini CLI**.
Paste this into your agent:

```text
Clone https://github.com/rishavm713-create/file-sutra, read AGENTS.md, run `python3 sorter.py --report`,
and tell me what is safe to delete. Do not move or delete anything.
```

The report holds your file names, which your agent sends to its AI provider. The app itself uploads nothing.

## What it does

| | |
|---|---|
| **One scan** | Your whole storage and any connected pendrive, SSD or hard disk. |
| **Safe to delete** | App caches, unfinished downloads, old installers and exact copies, each with a reason. |
| **Review** | Large files and old chats, never ticked for you. |
| **Organise** | Loose files in Downloads and Desktop move into folders by type. |
| **Better names** | Cleans messy names and dates camera photos and screenshots. Only the ones you tick, with Undo. |
| **Claude storage** | Old chat logs and caches. Memory, settings and skills are never listed. |

## You stay in control

- Scanning only reads. Files are organised when you press **Organise** and confirm. **Undo** puts them back.
- Nothing goes to the Trash until you press **Free up** and confirm.
- Only clearly safe items start ticked. Read the list and untick anything.
- Nothing is deleted for good. Items go to the Trash (on Windows and Google Drive, a `File Sutra Trash` folder).
- **Undo** puts the last step back, until you empty the Trash.
- System files, apps, projects, photo libraries, passwords and certificates are left alone.
- Plain Python. No AI, no upload, no account.

## Speed

On an Apple silicon Mac, a scan of about 70,000 files took 38 seconds. An external SSD with 11,000 files
adds about a minute. Slow USB sticks and hard disks take longer.

## Good to know

- Space comes back only after you empty the Trash, with the drive still connected.
- Moving a file that another app links to (such as video in an editing project) breaks the link. Folders
  with a project file beside the media are not reorganised.
- NTFS (Windows format) drives are read-only on a Mac.
- Windows is covered by automatic tests of the file logic; the screen has only been tried on a Mac.
- Google Photos: download with [Google Takeout](https://takeout.google.com) first; your online library is not changed.

## FAQ

**Is File Sutra a free Mac cleaner?** Yes. It is a free, open-source disk cleaner and file organizer for macOS and Windows.

**How do I organise my Downloads folder automatically?** Open File Sutra. It sorts loose files into folders by type, inside Downloads.

**Does it find duplicate files?** Yes, byte-for-byte copies only (same size, then SHA-256).

**Can it clean a pendrive or external SSD?** Yes. Connected drives are scanned too.

**Can it undo?** Yes, until you empty the Trash.

## Credits

Idea inspired by [kairothq/claude-photo-sorter](https://github.com/kairothq/claude-photo-sorter). The linked-web
look takes its cue from graph views such as [claude-obsidian](https://github.com/AgriciDaniel/claude-obsidian).
The code here is written separately. MIT licence.

<p align="center"><img src="docs/img/hero.gif" width="900" alt="File Sutra: every file, in its place. Turning 3D folders."></p>

<h3 align="center">Open it, and your messy folders sort and rename themselves.</h3>

<p align="center">A free file organizer and disk cleaner for Mac and Windows.</p>

<p align="center">
  <a href="https://github.com/rishavm713-create/file-sutra/actions/workflows/test.yml"><img src="https://github.com/rishavm713-create/file-sutra/actions/workflows/test.yml/badge.svg" alt="Tests on macOS and Windows"></a>
  <a href="https://github.com/rishavm713-create/file-sutra/releases/latest"><img src="https://img.shields.io/github/v/release/rishavm713-create/file-sutra?color=4f9dff" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/runs%20on-macOS%20%7C%20Windows-30363d?labelColor=161b22" alt="macOS and Windows">
  <img src="https://img.shields.io/badge/your%20files-nothing%20uploaded-1a5c2e?labelColor=161b22" alt="Nothing is uploaded">
  <a href="https://claude.com/claude-code"><img src="https://img.shields.io/badge/built%20with-Claude-8f3f26?labelColor=161b22" alt="Built with Claude"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-30363d?labelColor=161b22" alt="MIT licence"></a>
</p>

<p align="center">
  <a href="https://rishavm713-create.github.io/file-sutra/"><b>Website</b></a> ·
  <a href="#watch">Watch</a> ·
  <a href="#install">Install</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#what-it-does">Features</a> ·
  <a href="#what-it-never-touches">Safety</a> ·
  <a href="#questions">Questions</a>
</p>

## Sound familiar?

| You right now | What changes |
|---|---|
| **Downloads and Desktop full of loose files** | They go into folders by type |
| **Names that tell you nothing** | Cleaned, and screenshots and camera photos dated |
| **A full disk** | Caches, old installers and copies listed, each with a reason |

## Watch

<p align="center"><a href="docs/img/trailer.mp4"><img src="docs/img/trailer.gif" width="900" alt="Loose files fly into folders, names get cleaned, and safe-to-delete files are listed with reasons"></a><br><sub><a href="docs/img/trailer.mp4">MP4 version</a> · sample files</sub></p>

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

## How it works

```mermaid
flowchart LR
    A[Open the app] --> B[Loose files go into folders]
    B --> C[Messy names are tidied]
    C --> D[Safe-to-delete list, with reasons]
    D -->|you confirm| E[Trash]
    B -.->|Undo| A
```

## New in 1.5: it knows where things belong

<details>
<summary>Films, books, photos, instant search and one-press update</summary>

When a newer version is out, the version number in the top right corner becomes **Update**. Press it: no reinstall steps. (A Mac may ask for Full Disk Access again afterwards.)

On a Mac, the first screen asks for **Full Disk Access** once. That one switch covers your folders, external drives and Claude storage.

- **Series and films** get their own folders inside Movies or Videos (`S01E02` names; large 1080p files).
- **Books, resumes, invoices, IDs and certificates** are grouped inside Documents.
- **Photos, videos, music and documents** move from Downloads and Desktop to their home folders.
- **Instant search:** results as you type, filtered by type, with a preview button. Press Enter on a Mac to search inside documents.

Folders you made yourself are left as they are, and Undo puts everything back.

</details>

## What it does

<details>
<summary>Organise, rename, duplicates, free space and more</summary>

| | |
|---|---|
| 🗂 **Organises** | Loose files in Downloads, Desktop, Documents, Pictures, Videos, Music and at the top of other drives go into folders by type, in the same place. No folder is made for just one or two files. |
| ✏️ **Renames** | Cleans messy names and dates screenshots and camera photos. |
| 🔍 **Finds real duplicates** | Same size, then SHA-256. A similar name is never enough, and one copy is always kept. |
| 🧹 **Frees space** | Lists caches, old installers, unfinished downloads and copies, each with a reason. |
| 🎬 **Respects creative work** | PSDs go to Design. Beside a Premiere, After Effects or Resolve project, footage, images and audio stay put so links do not break. |
| 💾 **Any drive** | Pendrives, SSDs and hard disks are included. |
| 🔒 **Private** | Everything happens on your computer. Nothing is uploaded. |

</details>

## What it never touches

- System files, apps and photo libraries.
- Folders you made: only loose files are moved.
- Code projects.
- Password files, keys and certificates.
- Your Trash decision: nothing goes there until you confirm, and File Sutra never deletes for good.

Keep a backup of anything important. Cloud-synced folders sync the changes to your other devices.

## For coding agents

<details>
<summary>Optional: a read-only report for Claude Code, Codex or another agent</summary>

File Sutra needs no AI. If you want advice from Claude Code, Codex or another agent, it can read a report that changes nothing:

```bash
/Applications/"File Sutra.app"/Contents/MacOS/filesutra --report
```

```powershell
& "$HOME\FileSutra\filesutra.exe" --report
```

The report holds file names and paths, so read it before you share it.

</details>

## Questions

**When do I get the space back?** After you empty the Trash. On Windows, removed items wait in a `File Sutra Trash` folder.

**Why did a folder stay unsorted?** It may hold a code or video project, or it is a folder you made.

**Is Windows tested?** The file logic is tested on every change. The Windows app has not yet been tried on a real PC.

## Build it yourself

<details>
<summary>cargo commands</summary>

```bash
cargo test
cargo run --release -- --demo   # sample files only
```

</details>

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md). Bugs and ideas are welcome in [Issues](https://github.com/rishavm713-create/file-sutra/issues).

If File Sutra helped you, a ⭐ helps other people find it.

---

<p align="center">FileSutra is one of the <a href="https://rishavm713-create.github.io/sutra-intelligence-site/">Sutra Intelligence</a> products · Created by <a href="https://github.com/rishavm713-create">Rishav Mishra</a> · <a href="https://rishavm713-create.github.io/">Portfolio</a></p>

<p align="center"><a href="https://rishavm713-create.github.io/sutra-intelligence-site/">Sutra Intelligence</a> · <a href="https://editsutra.github.io/">EditSutra</a> · <a href="https://github.com/rishavm713-create/token-zombie">Token Zombie</a> · <a href="https://github.com/rishavm713-create/clientsutra">ClientSutra</a> · <a href="https://github.com/rishavm713-create/jobsutra">JobSutra</a> · <a href="https://github.com/rishavm713-create/websutra">WebSutra</a></p>

## Star history

<a href="https://star-history.com/#rishavm713-create/file-sutra&Date"><picture>
<source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=rishavm713-create/file-sutra&type=Date&theme=dark">
<img alt="Star history chart for rishavm713-create/file-sutra" src="https://api.star-history.com/svg?repos=rishavm713-create/file-sutra&type=Date" width="600">
</picture></a>

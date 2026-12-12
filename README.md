<p align="center">
  <img src="docs/icon.png?v=3" alt="File Sutra logo" width="160">
</p>

<p align="center">
  <a href="https://github.com/rishavm713-create/file-sutra/actions/workflows/test.yml"><img src="https://github.com/rishavm713-create/file-sutra/actions/workflows/test.yml/badge.svg" alt="Tests on macOS and Windows"></a>
  <img src="https://img.shields.io/badge/macOS%20%7C%20Windows-supported-111114" alt="macOS and Windows">
  <img src="https://img.shields.io/badge/local--first-no%20account-0071e3" alt="Local first, no account">
  <a href="https://claude.com/claude-code"><img src="https://img.shields.io/badge/made%20with-Claude%20Code-d97757" alt="Made with Claude Code"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-34c759" alt="MIT licence"></a>
</p>

<h1 align="center">File Sutra</h1>
<p align="center"><strong>A local-first file organizer and storage assistant.</strong><br>
Scan your files, find clutter, and bring order to your drives.</p>

<p align="center">
  <img src="docs/demo.gif" alt="File Sutra organising files into folders" width="800">
</p>

<p align="center">
  <a href="#installation"><strong>Install</strong></a> ·
  <a href="#what-it-does">Features</a> ·
  <a href="#safety-and-limitations">Safety</a> ·
  <a href="https://github.com/rishavm713-create/file-sutra/issues">Report a bug</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

## Why File Sutra?

Files accumulate across Downloads, Desktop, external drives and developer workflows. File Sutra is an open-source utility designed to help you inspect storage, organise common files and identify cleanup opportunities without sending your files to a File Sutra cloud service.

- **Organise:** group loose files by type.
- **Find clutter:** review large files, duplicates and selected cleanup candidates.
- **Understand storage:** scan local folders and connected drives.
- **Work locally:** no File Sutra account or hosted service is required.
- **Use with coding agents:** expose a read-only JSON report that an AI coding agent can inspect when you choose to share it.

## Installation

One command installs File Sutra as a normal app: in Applications on a Mac, in the Start menu on Windows.
No Terminal after that, no Python, no AI agent, no account.

### macOS

```bash
curl -fsSL https://raw.githubusercontent.com/rishavm713-create/file-sutra/main/install.sh | bash
```

### Windows

```powershell
irm https://raw.githubusercontent.com/rishavm713-create/file-sutra/main/install.ps1 | iex
```

## What it does

| Capability | What to expect |
|---|---|
| File organisation | Sorts supported loose files into category folders. |
| Duplicate detection | Checks candidate duplicates using file size and SHA-256. |
| Storage review | Surfaces large files and selected cleanup candidates. |
| External storage | Can scan supported connected drives. |
| Project protection | Recognises common project markers and bundled folders to avoid splitting them. |
| Recovery | Maintains operation history and supports undo for supported actions. |
| Agent workflow | `filesutra --report` prints a read-only JSON report. |

## Use with Claude Code, Codex or another coding agent

Run the report yourself:

```bash
# Mac
~/Applications/"File Sutra.app"/Contents/MacOS/filesutra --report
# Windows
& "$HOME\\FileSutra\\filesutra.exe" --report
```

You can then choose whether to share the report with an AI coding agent. The report can contain file names and paths, so review it before sharing. File Sutra itself does not upload the report to an AI provider.

Suggested agent prompt:

```text
Review this File Sutra report. Explain what is taking up space and identify
safe, reversible cleanup opportunities. Do not move, rename or delete anything.
Wait for my explicit approval before proposing any operation.
```

## Safety and limitations

File operations can have consequences. Read these notes before running the interactive application.

- **Organises by itself:** opening the app sorts loose files in Downloads, Desktop, Documents, Pictures, Videos, Music and at the top of other drives into type folders in the same place and tidies messy file names. Undo puts them back.
- Nothing goes to the Trash without your confirmation. Undo is not a substitute for a backup.
- **Creative work:** Photoshop and other design files go into a Design folder. Beside a Premiere, After Effects or Resolve project, the project, footage, images and audio stay where they are so links do not break; only papers, archives and installers are sorted.
- Moving files referenced by another application can break links. Keep media and assets together with their project files.
- System folders, project folders, application bundles, credentials and selected sensitive file types are protected by the current rules; no heuristic can guarantee that every personal file is recognised correctly.
- Cloud-synced folders may sync file changes to other devices.
- Windows file logic is covered by CI; the Windows interface has not had the same level of hands-on validation as macOS.
- File Sutra is not a backup product. Keep independent backups of important data.

Review the list before you confirm a clean-up.

## Development

Run the test suite:

```bash
cargo test
```

The GitHub Actions workflow runs the file-logic tests on macOS and Windows.

See [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines and [SECURITY.md](SECURITY.md) for responsible vulnerability reporting.

## Community

- [Bug reports](https://github.com/rishavm713-create/file-sutra/issues/new?template=bug_report.md)
- [Feature requests](https://github.com/rishavm713-create/file-sutra/issues/new?template=feature_request.md)
- [Discussions](https://github.com/rishavm713-create/file-sutra/discussions)
- [Releases](https://github.com/rishavm713-create/file-sutra/releases)

If File Sutra is useful, consider starring the repository. Stars help other people discover the project, and thoughtful bug reports, documentation improvements and code contributions help make it better.

## Credits

The idea was inspired by [kairothq/claude-photo-sorter](https://github.com/kairothq/claude-photo-sorter). The connected visual direction takes inspiration from graph-based knowledge interfaces such as [claude-obsidian](https://github.com/AgriciDaniel/claude-obsidian). File Sutra's code is written separately and is MIT-licensed.

---

Website: https://rishavm713-create.github.io/file-sutra/

A [SUTRA INTELLIGENCE](https://rishavm713-create.github.io/sutra-intelligence-site/) product · Created by [Rishav Mishra](https://github.com/rishavm713-create) · [Portfolio](https://rishavm713-create.github.io/) · [Token Zombie](https://rishavm713-create.github.io/token-zombie/) · [EditSutra](https://editsutra.github.io/)

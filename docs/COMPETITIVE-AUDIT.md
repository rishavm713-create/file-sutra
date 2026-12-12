# Competitive audit, 2026-12-12

Audited commit: fb39565. Related notes by others: `MORE-COMPETITORS.md`, `FEATURE-IDEAS.md` (not reviewed).

Source: GitHub API (`gh api`): repo data, latest release, file list, README and selected source files.
Nothing was cloned or run. Claims marked "README" were not checked in code. Test counts are files whose
name looks like a test, not test results. No code was copied. URLs: `https://github.com/<repo>`.

**File Sutra (us):** MIT. One Python file plus one HTML page, local web server, standard library only.
One test script, CI for Mac and Windows (`.github/workflows/test.yml`). No tagged release was checked.

## baturox/mac-cleaner
- MIT. Swift app + CLI + MCP server (`Package.swift`, `Sources/`). ~35 test files, CI. v0.3.0, 2026-11-21.
- Built-in never-delete list: SSH, cloud and git credentials, AI tool settings and memory (`Sources/CleanerCore/Safety.swift`).
- Protected paths matched by device+inode as well as name (`Safety.swift`).
- AI models (Hugging Face, Ollama, LM Studio) listed per model, marked "caution" (`AIModels.swift`).
- Git checks before removing clones; stale build folders; deletion history; signed self-update (README;
  `Git.swift`, `History.swift`, `Updates/`). Can delete permanently or to Trash (README).

## tw93/Mole
- GPL-3.0 (ideas only). Shell + Go; also Windows and Linux branches. ~169 test files, 8 workflows. V1.76.0, 2026-12-05.
- `--dry-run` on destructive commands, whitelist that stops the run if unreadable, operation log (README).
- Guarded delete helpers, protected paths and app categories incl. keychains and AI tools (`SECURITY_AUDIT.md`).
- App uninstaller, disk analyser, project build-folder purge. `clean`/`purge` delete permanently (README).

## hyperfield/ai-file-sorter
- AGPL-3.0 (ideas only). C++/CMake desktop app (`app/vcpkg.json`). ~132 test files. v2.1.2, 2026-12-08.
- Local or remote AI sorting; photo/document analysis (`app/lib/LlavaImageAnalyzer.cpp`, `DocumentTextAnalyzer.cpp`).
- Dry-run preview, persistent undo, category whitelists (README; `DryRunPreviewDialog.cpp`, `UndoManager.cpp`).

## keithhb33/FileMind
- **No licence file**: all rights reserved. TypeScript/Electron, needs Ollama; also a `cloud-service/`.
- 9 test files (`tests/`). No releases.
- Review screen with current vs proposed tree, approve, undo (README). Plan checking (`src/main/planValidator.ts`).
- Downloads missing Ollama models on launch (README).

## piedol/kipimo
- GPL-3.0 (ideas only). Rust menu-bar app, several crates. ~22 test files. v0.2.5, 2026-10-29. Apple silicon, macOS 15+.
- One guarded Trash module (`crates/clean/src/trash.rs`); Finder "Put Back" works (README).
- AI models, test browsers and items over 1 GB start **unticked**; caches of running apps skipped (README).
- Uninstaller, leftovers, disk map, startup items, updates (README; `crates/`).

## igeekfan/ft
- **No licence file** found (README has a License heading; terms unverified). Go (Wails) + React. No test files. v0.0.2, 2026-04-01.
- Duplicates by content or by name, filters for type/size/folder, bulk selection, Trash (README; `scanner.go`).
- Space analysis and scan history (`frontend/src/components/SpaceAnalysis.tsx`, `ScanHistory.tsx`).

## ARTEMISOUND/local-ai-file-system-assistant
- MIT. Python + Streamlit + Ollama; heavy dependencies (`requirements.txt`). No tests, no releases.
- **Only 6 files are published.** `app.py` imports `engine/`, `ai/`, `services/`, `assistant/`, which are
  missing, so dry run, undo, watching and voice (README) cannot be verified or run.

## Yuch3nE/luciddesk
- MIT. Rust, Windows only, desktop icon panels (a Fences alternative). ~9 test files. v0.28.9, 2026-12-01.
- Grouping is display-only; files are not moved on disk (README). Preview of one-click arrange, undo,
  backup/restore, CLI with `--dry-run` (README; `cli/`). Not a cleaner; little overlap with us.

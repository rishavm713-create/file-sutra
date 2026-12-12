# File Sutra: instructions for coding agents

- `cargo run --release -- --report [folder]` prints JSON of what a scan found. Read only. Start here.
- `cargo run --release -- --demo` opens the app on made-up sample files.
- `cargo run --release` opens the app. **It organises and renames loose files in the user folders and other drives by itself** (undo is in the page).
- `cargo test` runs the tests. The app is in `src/`; `index.html` is built into it.

## Rules

- Never trash the user's files without their confirmation in the app. Organising and renaming may run by themselves and must be undoable.
- Never delete files; use the Trash. Never touch system, project or secret files.
- Keep dependencies few.

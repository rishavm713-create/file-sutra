# File Sutra: instructions for coding agents

- `cargo run --release -- --report [folder]` prints JSON of what a scan found. Read only. Start here.
- `cargo run --release -- --demo` opens the app on made-up sample files.
- `cargo run --release` opens the app. **It organises Downloads and Desktop by itself** (undo is in the page).
- `cargo test` runs the tests. The app is in `src/`; `index.html` is built into it.

## Rules

- Never trash or rename the user's files without their confirmation in the app. Organising may run by itself.
- Never delete files; use the Trash. Never touch system, project or secret files.
- Keep dependencies few.

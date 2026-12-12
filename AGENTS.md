# File Sutra: instructions for coding agents

For Claude Code, OpenAI Codex, ChatGPT desktop agents, Cursor, Gemini CLI and any agent that can run commands
on the user's computer. A chat website without access to the computer cannot run it.

## Commands
- `python3 sorter.py --report [folder]` prints JSON of what a scan found. Read only. Start here.
- `python3 sorter.py --demo` opens the app on made-up sample files.
- `python3 sorter.py` opens the app and performs a read-only scan. It does not change files unless the user selects actions and confirms them.
- `python3 test_sorter.py` runs the tests.

## Rules
- Never move, rename or trash the user's files without explicit user selection and confirmation in the app.
- Never preselect files for a file operation or trigger `/sort` as part of scanning.
- Keep scanning read-only. Show source and destination paths before moving files.
- Keep Trash/cleanup separate from organisation and require its own confirmation.
- Preserve operation history and undo behaviour; add regression tests for every safety-sensitive change.
- The report holds file names and paths. Tell the user they reach your model provider if you read it.
- Python 3 standard library only: no dependencies.

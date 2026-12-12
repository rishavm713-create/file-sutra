# File Sutra: instructions for coding agents

For Claude Code, OpenAI Codex, ChatGPT desktop agents, Cursor, Gemini CLI and any agent that can run commands
on the user's computer. A chat website without access to the computer cannot run it.

## Commands
- `python3 sorter.py --report [folder]` prints JSON of what a scan found. Read only. Start here.
- `python3 sorter.py --demo` opens the app on made-up sample files.
- `python3 sorter.py` opens the app. **It organises Downloads and Desktop by itself** (undo is in the page).
  Ask the user before running this.
- `python3 test_sorter.py` runs the tests.

## Rules
- Never delete, move or trash the user's files yourself; let the user press the buttons in the app.
- The report holds file names and paths. Tell the user they reach your model provider if you read it.
- Python 3 standard library only: no dependencies.

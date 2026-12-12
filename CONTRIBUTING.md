# Contributing to File Sutra

Thanks for helping improve File Sutra. Contributions of code, documentation, testing and thoughtful bug reports are welcome.

## Before opening a pull request

1. Search existing issues and pull requests to avoid duplicate work.
2. For substantial changes, open an issue first to discuss the approach.
3. Keep changes focused and explain the user problem they solve.
4. Never include personal file names, paths, screenshots or scan reports from your own machine in tests or issue reports.
5. Do not add telemetry, cloud uploads, destructive defaults or background file operations without an explicit design discussion.

## Safety requirements

File Sutra handles personal files. Safety is a product requirement, not an optional enhancement.

- Read-only scanning must not modify files.
- Never delete, move, rename or overwrite user data without explicit user action.
- Show a clear preview of the exact paths and operations before execution.
- Require explicit approval for each proposed file operation.
- Destructive actions must have a separate confirmation.
- Preserve an operation log and provide recovery where technically possible.
- Treat symlinks, cloud placeholders, application bundles, project folders and unknown file types conservatively.
- Add regression tests for both the intended operation and the cases that must remain untouched.

## Development checks

Run:

```bash
python3 test_sorter.py
```

The CI workflow runs the test suite on macOS and Windows. If you change platform-specific behaviour, describe what you tested and on which operating system.

## Pull request checklist

- [ ] The change solves a clearly described problem.
- [ ] Tests cover the new behaviour and relevant safety boundaries.
- [ ] No personal data or machine-specific paths are committed.
- [ ] Documentation and screenshots are updated when behaviour changes.
- [ ] Limitations and platform coverage are stated honestly.

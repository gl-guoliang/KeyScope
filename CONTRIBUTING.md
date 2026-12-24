# Contributing

Use the Windows build and test steps in [README.md](README.md). Keep CLI JSON and MCP tool behavior consistent with the UI.

- Add parser fixtures in an isolated directory. Replace personal commands and paths with examples.
- Preserve unknown and reserved probe states. A matching configuration is only a clue about ownership.
- When changing capture behavior, test both Ctrl keys, held modifiers, Escape, blur, stale heartbeats and ordinary text entry outside the recorder. Keep hooks out of CLI and MCP execution.
- For UI changes, run tests/ui.py and inspect both the desktop window and browser view. Keep the narrow layout usable.

In bug reports, include the app version, Windows version, launch mode, steps, expected outcome and actual outcome. Avoid sharing full exports, local URLs or personal shortcut settings.

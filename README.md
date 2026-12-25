# KeyScope

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md)

[Download for 32-bit Windows (x86)](https://github.com/gl-guoliang/KeyScope/releases/download/v0.2.1/KeyScope-0.2.1-win-x86.zip) · [Download for 64-bit Windows (x64)](https://github.com/gl-guoliang/KeyScope/releases/download/v0.2.1/KeyScope-0.2.1-win-x64.zip)

A small tool that finds clashing Windows shortcuts. Written in Rust. The desktop window, the local browser UI, the command line and five MCP tools all share the same engine.

![Interactive keyboard map and registration results (sample settings)](assets/preview.png)

## Highlights

- **48-key occupancy map**: switch between Ctrl, Shift, Alt and Win to check each key's registration status in one view.
- **Compare and re-scan**: quit the app you suspect, then re-scan with the same modifier set and the changed keys get highlighted.
- **Alternative suggestions**: for a passing combination, KeyScope offers up to three replacement keys.
- **Configuration reading**: it reads the user settings of PowerToys, Windows Terminal, VS Code, Cursor and Windsurf, plus your own optional entries.
- **Five MCP tools**: check_shortcut, probe_layout, suggest_shortcuts, list_shortcuts and find_conflicts. They run over stdio, so you do not need the UI open.
- **Privacy first**: the UI is served from a random port on 127.0.0.1 with all assets embedded. There is no telemetry or upload API.

## Run on Windows

Check **Settings → System → About → System type**. Choose x86 for 32-bit Windows and x64 for 64-bit Windows. The UI is in Simplified Chinese.

Extract the whole archive. Double-click **KeyScope.exe** for the desktop window, or double-click **KeyScope-Web.cmd** to open it in a browser. For the GNU build, keep WebView2Loader.dll next to the executable. The desktop version uses the Microsoft Edge WebView2 Runtime and falls back to the browser if initialization fails. This build is unsigned.

1. Click the big keycaps or the shortcut field. Wait for the green protection message before testing global shortcuts. Press Esc to finish. Use manual entry for combinations with a big impact.
2. Click modifiers and keys on the map. Green means registration succeeded, orange means a duplicate registration, and gray means a reserved key or an inconclusive result. A blue dot marks a configuration entry.
3. Close the app you suspect, then run the comparison with the same modifier set. Pick an alternative or inspect the matching configuration entries.

A successful probe is released right away. Registration alone cannot identify the process holding the shortcut, and it cannot rule out keyboard hooks, input methods and in-app handlers. Configuration matches can exist while an app is closed. The UI re-scans the settings on demand. See the [sample configuration](README.zh-CN.md#配置覆盖).

## Command line and MCP

```powershell
.\KeyScope.exe web
.\KeyScope.exe check Ctrl+Shift+A
.\KeyScope.exe map Ctrl+Shift
.\KeyScope.exe conflicts
.\KeyScope.exe suggest Ctrl+Shift+A
.\KeyScope.exe scan
```

The five query commands return JSON. For MCP, click **接入 MCP** in the UI to copy the local stdio configuration. The executable takes one argument, **mcp**. Clients can call check_shortcut, probe_layout, suggest_shortcuts, list_shortcuts and find_conflicts without opening the graphical UI.

## Build and test

Use stable Rust with the MSVC toolchain on Windows x64. The UI assets under src are embedded at compile time. Tests temporarily register and release shortcuts and use isolated configuration fixtures.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
python scripts/package.py target/release dist
```

The optional packaging step needs Python 3.11+ and a fresh output folder. With the GNU toolchain, put the matching x86 or x64 WebView2Loader.dll from the locked webview2-com-sys crate on PATH and next to the built executable before packaging. UI regression tests need Python Playwright and Edge, and must run on an interactive Windows desktop:

```powershell
python -X utf8 tests/ui.py dist/KeyScope.exe
```

### Build the 32-bit edition on a 64-bit Windows host

~~~powershell
rustup target add i686-pc-windows-msvc
cargo test --locked --target i686-pc-windows-msvc
cargo build --locked --release --target i686-pc-windows-msvc
python scripts/package.py target/i686-pc-windows-msvc/release dist-x86 --arch x86
~~~

For a 64-bit build use `x86_64-pc-windows-msvc` and `--arch x64` with a separate output folder.

## License

[MIT](LICENSE). See [third-party notices](THIRD-PARTY.md) for dependencies and the WebView2 SDK terms.

# KeyScope

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md)

[macOS 14+ Universal Beta](mac/README.md) for Apple Silicon and Intel · Ad hoc signature, no Apple notarization. The Windows instructions below apply to v0.3.0.

[![Windows checks](https://github.com/gl-guoliang/KeyScope/actions/workflows/ci.yml/badge.svg)](https://github.com/gl-guoliang/KeyScope/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/gl-guoliang/KeyScope)](https://github.com/gl-guoliang/KeyScope/releases/latest) [![Downloads](https://img.shields.io/github/downloads/gl-guoliang/KeyScope/total)](https://github.com/gl-guoliang/KeyScope/releases) [![MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

**Find out why a Windows shortcut stopped working.** Check a key combination, inspect matching settings and running apps, then try a free alternative. Use the desktop window, browser, CLI or five MCP tools.

**Windows downloads** · [32-bit (x86)](https://github.com/gl-guoliang/KeyScope/releases/download/v0.3.0/KeyScope-0.3.0-win-x86.zip) · [64-bit (x64)](https://github.com/gl-guoliang/KeyScope/releases/download/v0.3.0/KeyScope-0.3.0-win-x64.zip) · [Release notes & checksums](https://github.com/gl-guoliang/KeyScope/releases/tag/v0.3.0)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/preview-dark.png">
  <img src="assets/preview.png" alt="KeyScope showing the 48-key map, shortcut availability and alternative combinations">
</picture>

## Trace a shortcut conflict

1. Click the keycaps and press your shortcut once the green protection message appears. For combinations that might lock the screen or close a window, use **Type** instead.
2. Open **Inspect sources**. KeyScope puts matching global bindings with a running process first when Windows reports a duplicate registration. In-app bindings are listed separately.
3. Close one candidate yourself and select **Recheck shortcut**. Compare the previous result with the new one. For a whole keyboard layer, choose **Recheck & compare**.

![A sample global shortcut in a running Python demo and an in-app binding](assets/sources.png)

In this example a Python test program registered **Ctrl+Shift+M**. After it released the key, the status changed from **In use** to **Available**. The two screenshots show the same test with sample settings.

Windows does not report the owner of a registered shortcut. A matching process name is a lead. A successful test registration is immediately released. Keyboard hooks, input methods or in-app commands can still handle the keys.

## Get started

Extract the ZIP and open **KeyScope.exe** or **KeyScope-Web.cmd**. Choose x86 for 32-bit Windows and x64 for 64-bit Windows. The desktop window uses the Microsoft Edge WebView2 Runtime and falls back to the browser if initialization fails. Builds are unsigned.

The top bar lets you choose English, Simplified Chinese, Traditional Chinese or Japanese. Pick light, dark or the system theme. Both preferences are shared across launches.

The map covers 26 letters, 10 digits and F1–F12. Green indicates availability, orange indicates a duplicate registration, and grey indicates a reserved key or an inconclusive result. A blue dot marks a saved binding. Click a key for up to three alternatives.

## Add your own bindings

KeyScope reads selected settings from PowerToys, Windows Terminal, VS Code, Cursor and Windsurf. Add other shortcuts to `%APPDATA%\KeyScope\bindings.json` and click **Rescan**. Merge entries into any existing array.

~~~json
[
  {"app":"My capture tool","key":"Ctrl+Shift+M","action":"Capture region","global":true,"process":"Capture.exe"}
]
~~~

The optional `process` field accepts an executable name without a directory. Checks compare names in memory. KeyScope only returns process status for relevant bindings. See [privacy details](PRIVACY.md).

## Command line and MCP

```powershell
.\KeyScope.exe web
.\KeyScope.exe check Ctrl+Shift+A
.\KeyScope.exe map Ctrl+Shift
.\KeyScope.exe conflicts
.\KeyScope.exe suggest Ctrl+Shift+A
.\KeyScope.exe scan
```

The five query commands return JSON. The CLI `check` command and MCP `check_shortcut` tool include `evidence.findings`, ordered by relevance and linked to `matches` by zero-based `matchIndex`. For MCP, click **Connect MCP** in the UI to copy the local stdio configuration. The executable takes one argument, **mcp**. Clients can call check_shortcut, probe_layout, suggest_shortcuts, list_shortcuts and find_conflicts without opening the graphical UI.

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

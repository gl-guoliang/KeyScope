# Changes

## 0.4.0-beta.1 · macOS

- Added a universal macOS 14+ app with an AppKit window, WKWebView and native JSON save dialog.
- Added Command and Option key support, symbolic shortcut detection, temporary registration checks and editor configuration scanning to the desktop, browser, CLI and MCP interfaces.
- Added a macOS build and packaged app tests. Windows v0.3.0 remains the stable release.

## 0.3.0

- Select English, Simplified Chinese, Traditional Chinese or Japanese in either interface.
- Follow the system theme or choose light or dark. Both choices persist between launches.
- Inspect global and in-app bindings, matching process names and before/after registration results.
- Added structured evidence to the CLI and MCP shortcut checks. Custom bindings may specify a process basename.
- Keep the selected modifier layer when an earlier check finishes late.

## 0.2.1

- Added a 32-bit Windows x86 package alongside the x64 build.
- Test both architectures on Windows and check package architecture before distribution.
- Added bilingual bug report and feature request forms.

## 0.2.0

- Added a Windows desktop host and kept browser mode under `web`.
- Added an interactive 48-key map, comparison by modifier set and configuration details.
- Cached the UI configuration snapshot until a rescan. Registration checks remain live.
- Removed duplicate suggestions and identical declarations. Refined PowerToys Run scope.

## 0.1.1

- Added focus-based recording, left and right modifier handling and temporary shortcut protection.

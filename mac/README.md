# KeyScope for macOS · 0.4.0 Beta 1

[Download the Universal ZIP](https://github.com/gl-guoliang/KeyScope/releases/download/v0.4.0-beta.1/KeyScope-0.4.0-beta.1-macos-universal.zip) · [Checksums](https://github.com/gl-guoliang/KeyScope/releases/tag/v0.4.0-beta.1) · [简体中文](#中文使用说明)

## Quick start

Requires macOS 14 or later on Apple Silicon or Intel. Unzip the archive and drag KeyScope.app into Applications. This beta has an ad hoc signature and lacks Apple Developer ID signing and notarization. macOS may block launch. You can also build locally from the release tag.

Select the shortcut field and press a combination. Press Esc to finish. For combinations that launch an app, switch spaces, quit or lock the screen, use manual entry such as `Cmd+Space`. Recording only sees events delivered to the focused window. System and menu shortcuts can still take effect.

KeyScope reads supported enabled macOS symbolic shortcuts, then tries temporary hotkey registration for other combinations and releases successful registrations immediately. The map covers letters, digits and F1–F12 at US ANSI positions. Results can differ on other layouts. An available result only describes this registration check. Apps can handle keys in other ways. A conflict does not reveal the owning process.

The default Code, Cursor and Windsurf user profiles are scanned under `~/Library/Application Support/<product>/User/keybindings.json`. Add your own records to `~/Library/Application Support/KeyScope/bindings.json` if needed.

```json
[{"app":"Example","key":"Cmd+Shift+A","action":"Capture","global":true}]
```

## CLI and MCP

```sh
ks=/Applications/KeyScope.app/Contents/MacOS/keyscope
"$ks" check '⌘⇧A'
"$ks" map Cmd+Option
"$ks" scan
"$ks" web
```

For an MCP client using stdio, point the command to the executable inside the app. Adjust the path if installed elsewhere.

```json
{
  "mcpServers": {
    "keyscope": {
      "command": "/Applications/KeyScope.app/Contents/MacOS/keyscope",
      "args": ["mcp"]
    }
  }
}
```

The tools are `check_shortcut`, `probe_layout`, `suggest_shortcuts`, `list_shortcuts` and `find_conflicts`. Only connect trusted clients. Queries can include app names, commands and conditions from local configuration.

## 中文使用说明

支持 macOS 14 及以上版本，Apple Silicon 和 Intel 共用同一份安装包。解压后把 KeyScope.app 拖到「应用程序」。此测试版只有本地临时签名，未使用 Apple Developer ID 签名，也未经 Apple 公证，系统可能阻止打开。也可以从发布标签自行编译。

点击录入框后按组合键，按 Esc 结束。录入只接收当前窗口收到的按键，系统和应用菜单仍可能执行快捷键。切换桌面、退出、锁屏等组合请使用手动输入，例如 `Cmd+Space`。支持 ⌘ Command、⌥ Option、⌃ Control、⇧ Shift。

程序读取能识别的已启用系统快捷键，对其他组合尝试临时注册，成功后立即释放。48 键图按美式 ANSI 键位显示。不同键盘布局可能有差异。可注册的组合仍可能被其他应用响应，也无法仅凭冲突确定占用者。

默认扫描 VS Code、Cursor 和 Windsurf 的用户自定义键位。可在 `~/Library/Application Support/KeyScope/bindings.json` 添加自定义记录。命令行与 MCP 配置见上方示例。只连接可信客户端，导出前请检查操作名与命令内容。

## Build and test on a Mac / 在 Mac 上编译和测试

Use Xcode Command Line Tools, stable Rust via rustup and Python 3 in a logged-in desktop session. Run from the repository root.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo test --locked
bash scripts/package-macos.sh
python3 tests/macos.py dist/macos/KeyScope.app/Contents/MacOS/keyscope
```

# KeyScope

检测 Windows 快捷键冲突的小工具。使用 Rust 编写，桌面窗口、本地浏览器界面、命令行和 5 个 MCP 工具共用同一个引擎。

![交互式键盘占用图与注册结果（示例配置）](assets/preview.png)

## 功能特点

- **48 键占用图**：切换 Ctrl、Shift、Alt、Win，一次查看各键的注册状态。
- **对比再检测**：退出疑似占用的应用后，在同一组修饰键下重新检测，变化的键会高亮。
- **替代组合建议**：基于检测通过的组合，给出最多 3 个替代键。
- **配置读取**：读取 PowerToys、Windows Terminal、VS Code、Cursor、Windsurf 的用户配置和可选的手工登记项。
- **5 个 MCP 工具**：check_shortcut、probe_layout、suggest_shortcuts、list_shortcuts、find_conflicts。走 stdio，无需打开界面。
- **隐私优先**：界面仅在 127.0.0.1 随机端口提供，资源内置。没有遥测和上传接口。

## 在 Windows x64 上运行

解压整个压缩包。双击 **KeyScope.exe** 打开桌面窗口，双击 **KeyScope-Web.cmd** 在浏览器中打开。GNU 构建请把 WebView2Loader.dll 放在可执行文件旁边。桌面版使用 Microsoft Edge WebView2 Runtime，初始化失败时自动回退到浏览器。此构建未签名。

1. 点击大键帽或快捷键输入框。看到绿色保护提示后再测试全局快捷键。按 Esc 退出。影响较大的组合请用手动输入。
2. 在占用图上点击修饰键和按键。绿色表示注册成功，橙色表示重复注册，灰色表示保留键或无法判定。蓝点表示有配置声明。
3. 自行退出疑似应用后，在同一组修饰键下执行对比。选择替代组合或查看匹配的配置条目。

探测成功后立即释放。仅凭注册无法确定占用进程，也无法排除键盘钩子、输入法和应用内处理。配置匹配可能在应用未运行时存在。界面按需重新扫描设置。支持的配置源和示例见各语言 README。

## 命令行与 MCP

```powershell
.\KeyScope.exe web
.\KeyScope.exe check Ctrl+Shift+A
.\KeyScope.exe map Ctrl+Shift
.\KeyScope.exe conflicts
.\KeyScope.exe suggest Ctrl+Shift+A
.\KeyScope.exe scan
```

5 个查询命令返回 JSON。MCP 请点击界面上的 **接入 MCP** 复制本地 stdio 配置。可执行文件只接受一个参数 **mcp**。客户端可调用 check_shortcut、probe_layout、suggest_shortcuts、list_shortcuts、find_conflicts，无需打开图形界面。

## 构建与测试

使用 Windows x64 和 MSVC 工具链的 stable Rust。src 内的界面资源在编译时嵌入。测试会临时注册并释放快捷键，并使用隔离的配置样例。

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
python scripts/package.py target/release dist
```

可选的打包步骤需要 Python 3.11+ 和一个空的目标文件夹。GNU 工具链请把锁定版本 webview2-com-sys 中的 x64 WebView2Loader.dll 放入 PATH，并在打包前放在可执行文件旁。UI 回归测试需要 Python Playwright 和 Edge，请在交互式 Windows 桌面上运行：

```powershell
python -X utf8 tests/ui.py dist/KeyScope.exe
```

## 语言 / Language

- [English](README.md)
- [简体中文](README.zh-CN.md)
- [繁體中文](README.zh-TW.md)
- [日本語](README.ja.md)

## 许可证

[MIT](LICENSE)。依赖与 WebView2 SDK 条款见 [third-party notices](THIRD-PARTY.md)。

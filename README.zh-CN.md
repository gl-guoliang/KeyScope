# KeyScope

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md)

[macOS 14+ 通用测试版与使用说明](mac/README.md#中文使用说明) · 支持 Apple Silicon 和 Intel，使用临时签名，未经 Apple 公证。以下为 Windows v0.3.0 说明。

[下载 Windows 32 位版（x86）](https://github.com/gl-guoliang/KeyScope/releases/download/v0.3.0/KeyScope-0.3.0-win-x86.zip) · [下载 Windows 64 位版（x64）](https://github.com/gl-guoliang/KeyScope/releases/download/v0.3.0/KeyScope-0.3.0-win-x64.zip)

检测 Windows 快捷键冲突的小工具。使用 Rust 编写，桌面窗口、本地浏览器界面、命令行和 5 个 MCP 工具共用同一个引擎。

![交互式键盘占用图与注册结果](assets/preview.png)

## 在 Windows 上运行

在 Windows「设置 → 系统 → 关于」中查看「系统类型」。32 位系统选 x86，64 位系统选 x64。

解压整个文件夹。双击 `KeyScope.exe` 启动独立桌面窗口，双击 `KeyScope-Web.cmd` 在默认浏览器中打开。顶栏可选择简体中文、繁体中文、英文或日文，外观支持浅色、深色和跟随系统。桌面和浏览器共用偏好设置。若压缩包内含 `WebView2Loader.dll`，请将它和同一版本的程序放在一起。程序未签名，通常无需管理员权限。

桌面模式使用 Win32 和 Microsoft Edge WebView2 Runtime。初始化失败时会尝试用浏览器打开。关闭桌面窗口会结束本次进程。浏览器模式在约 150 秒没有收到请求后退出。休眠标签页若提示连接断开，请重新启动。

## 排查一个失效的快捷键

1. 点击输入框或上方键帽，看到绿色「快捷键保护已开启」后，直接按组合键。按住 Ctrl 可连续换主键，每次自动检测。按 Esc 或点击别处退出。点「手动输入」可输入或粘贴 `Ctrl+Shift+A`，回车确认。
2. 查看注册状态和配置匹配。已占用表示 Windows 对注册请求返回 1409。当前可注册表示临时注册成功并已释放。可注册的键仍可能被窗口内部逻辑、输入法、系统功能或键盘钩子处理。其他系统错误将显示错误码。
3. 在主页「快捷键占用图」选择修饰键。图中有 26 个字母、10 个数字和 12 个功能键。蓝点表示有配置声明。保留键不进行注册测试。让疑似应用退出，再点「重新检测并对比」。发生变化的键会高亮。对比以同一组修饰键最近一次完整检测为基准，切换修饰键或重新扫描会重置基准。
4. 点击图中某个键，查看最多三个替代组合。点击「来源分析」可核对应用、操作及生效条件。替代键通过当时的临时注册测试，且不在已读配置中。请在目标应用中确认后自行设置。

Windows 的 [RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey) 不返回占用进程。配置匹配只提供线索。程序不关闭应用，也不修改快捷键配置。多数无修饰键的单键只查配置，F12 等已知保留键跳过探测。标点按美式键位映射，不解析键盘布局和扫描码。支持 Ctrl、Alt、Shift、Win 与单个主键。

## 来源分析

系统提示已占用时，优先列出全局配置匹配且检测到同名进程的应用。应用内操作单独显示。逐个退出疑似应用，再点「重新检测此键」比较前后状态。同名进程和已保存的配置都只是线索。

![来源分析示例](assets/sources.png)

自定义配置可填 `process`，仅填写程序文件名。CLI 的 `check` 和 MCP 的 `check_shortcut` 在 `evidence.findings` 返回排查顺序，其中 `matchIndex` 对应 `matches` 从 0 开始的下标。

[查看深色界面](assets/preview-dark.png)

## 录入时的保护范围

- 聚焦快捷键框后，页面会阻止可取消的浏览器默认动作。Windows 端会核对前台窗口和桌面窗口句柄或本次录入的标签页标记，临时使用 [WH_KEYBOARD_LL](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc) 拦截修饰键及组合键。仅保留当前修饰键状态和最近一次待显示的组合，不写按键日志，不保存输入历史。此功能仅在图形界面的录入框获得焦点时启动，CLI 查询和 MCP 服务不启动拦截。
- 按 Esc、点到其他位置、离开前台或关闭标签页，保护停止。页面停止续期约半秒后，保护自动过期。重新聚焦时会再次尝试开启。保护期间 Ctrl+C、Ctrl+V 等也会作为组合键检测，需要粘贴时用「手动输入」。
- 出现「仅网页录入」「正在开启」「保护已暂停」时，系统和其他应用可能先处理按键。系统安全组合、输入法、其他先行拦截的程序及高权限窗口不保证能阻止。可能锁屏、关窗口、发送消息或改变工作状态的按键，请直接手输。

## 配置覆盖

- PowerToys 读取当前用户已启用模块中带 ctrl、shift、win、alt 和 code 的设置。跳过 Default 前缀字段和未分配键位。部分 PowerToys Run 操作会标记为应用内。其他模块的全局声明仍可能依赖特定场景。
- Windows Terminal 读取商店稳定版和常规安装版 settings.json 中的 keybindings 或旧版 actions。
- VS Code、Cursor、Windsurf 读取当前用户默认配置目录下的 keybindings.json，保留 when 条件供人工核对。跳过移除绑定的命令和连续和弦，不解析扩展默认键位或命名配置文件。
- 其他程序可以手动登记。将下方示例另存为 `%APPDATA%\KeyScope\bindings.json`，按实际情况修改，保存后点击「重新扫描」。应用未运行时也会显示登记项。请勿覆盖已有配置。

```json
[
  {"app":"截图软件","key":"Ctrl+Shift+A","action":"区域截图","global":true,"process":"Capture.exe"},
  {"app":"文本编辑器","key":"Ctrl+Shift+A","action":"选择段落","global":false}
]
```

同一个组合至少有两条配置且其中包含全局声明时列为潜在冲突。全是应用内的声明不据此报警。只加载不超过 4 MiB 的 UTF-8 配置。导出将保存所有已读取的绑定、操作名和生效条件，适合留档，不能直接还原应用设置。分享前请检查内容。

## MCP 与命令行

点界面右上角「接入 MCP」，复制含当前实际路径的 JSON，在支持 stdio 的客户端中合并 keyscope 项。Codex 可在 PowerShell 中进入 exe 所在目录，运行下列命令注册。也可手动编辑客户端的 MCP 配置。移动 exe 后要更新路径。

```powershell
codex mcp add keyscope -- (Resolve-Path .\KeyScope.exe).Path mcp
```

MCP 使用独立的标准输入输出进程，无需先打开界面。网页仅在 127.0.0.1 随机端口运行，界面资源内置。连接后客户端能取得应用名、操作名、条件和快捷键记录。KeyScope 自身不向外网发送数据，客户端如何使用工具结果由客户端配置决定。

| MCP 工具 | 参数示例 | PowerShell 等价命令 |
| --- | --- | --- |
| check_shortcut | `{"shortcut":"Ctrl+Shift+A"}` | `.\KeyScope.exe check Ctrl+Shift+A` |
| probe_layout | `{"shortcut":"Ctrl+Shift"}` | `.\KeyScope.exe map Ctrl+Shift` |
| suggest_shortcuts | `{"shortcut":"Ctrl+Shift+A"}` | `.\KeyScope.exe suggest Ctrl+Shift+A` |
| list_shortcuts | `{}` | `.\KeyScope.exe scan` |
| find_conflicts | `{}` | `.\KeyScope.exe conflicts` |

命令行输出 UTF-8 JSON。无参数、desktop 或 ui 打开桌面窗口，web 打开浏览器，serve 仅输出临时本机地址，mcp 启动标准输入输出服务。可问助手「检查 Ctrl+Shift+A 有哪些已知配置，并给出三个替代键」。

更多隐私细节见 [PRIVACY.md](PRIVACY.md)。

## 从源码构建 32 位版

在 64 位 Windows 上使用 Rust MSVC 工具链和 Python 3.11 或更高版本。

~~~powershell
rustup target add i686-pc-windows-msvc
cargo test --locked --target i686-pc-windows-msvc
cargo build --locked --release --target i686-pc-windows-msvc
python scripts/package.py target/i686-pc-windows-msvc/release dist-x86 --arch x86
~~~

编译 64 位版时将目标改为 `x86_64-pc-windows-msvc`，使用单独的输出目录和 `--arch x64`。

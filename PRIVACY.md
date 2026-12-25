# 本地数据与录入保护

## macOS Beta

macOS 版不安装键盘钩子，只读取当前窗口收到的录入事件。程序读取支持的系统快捷键和编辑器配置，临时注册成功后立即释放。自定义记录可通过进程名匹配运行中的应用。配置和外观文件位于 `~/Library/Application Support/KeyScope/`。桌面版使用临时 WKWebView 数据存储和随机本地端口。导出和 MCP 查询可能包含个人配置。

The Mac app receives keystrokes only in the focused recorder. It reads supported system and editor bindings and briefly tests hotkey registration. Manual records can match a running application's executable name. Files in `~/Library/Application Support/KeyScope/` include optional bindings.json and appearance.txt. The app uses a nonpersistent WKWebView data store and a random loopback port. Exports and MCP queries may contain private configuration.

## Windows

- 桌面版和浏览器版共用 `%LOCALAPPDATA%\KeyScope\appearance.txt`，仅保存界面语言和主题。删除此文件会在下次启动时恢复自动选择。
- 对匹配到配置的组合进行检测时，程序可能读取 Windows 进程快照，在内存中比对可执行文件名。检测结果仅包含相关配置对应的程序名和是否检测到同名进程。不会保存或返回完整进程清单。自定义配置中的 `process` 字段也会出现在配置导出及 MCP 查询中。

KeyScope stores language and theme preferences locally. It checks process names against matching shortcut definitions in memory. Results can include matching app names and running status. The full process list is neither stored nor returned. Shortcut settings are read only. The recorder operates while focused and does not log key history. Review exported JSON and grant MCP access only to clients you trust.

- 界面由本机 127.0.0.1 随机端口提供，资源内置。请勿转发本机地址。KeyScope 没有遥测和上传接口。WebView2 与浏览器自身可能保存缓存、浏览历史或下载记录。桌面版使用 `%LOCALAPPDATA%\KeyScope\WebView2` 存储 WebView2 配置。
- 界面启动及重新扫描时读取支持的快捷键配置，在内存中保存扫描快照。每次 CLI 或 MCP 查询读取当前配置。配置只读。导出的 JSON 可能包含个人操作名、命令和条件，请检查后再分享。
- 进入录入框时会尝试临时启用 Windows 低级键盘钩子。仅在目标窗口位于前台且页面持续续期时处理组合。后台窗口或过期会话不拦截。只向当前页面返回修饰键状态及最近一个待显示的组合，不生成输入日志。按 Esc 或移出焦点结束录入。保护无法覆盖所有系统快捷键。
- CLI 和 MCP 不启用录入钩子。MCP 通过标准输入输出运行，客户端可读取扫描结果。请只向可信客户端授权，并检查客户端的数据处理设置。

# KeyScope

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md)

[macOS 14+ 通用測試版與使用說明](mac/README.md#中文使用说明) · 支援 Apple Silicon 和 Intel，使用臨時簽章，未經 Apple 公證。以下為 Windows v0.3.0 說明。

[下載 Windows 32 位元版（x86）](https://github.com/gl-guoliang/KeyScope/releases/download/v0.3.0/KeyScope-0.3.0-win-x86.zip) · [下載 Windows 64 位元版（x64）](https://github.com/gl-guoliang/KeyScope/releases/download/v0.3.0/KeyScope-0.3.0-win-x64.zip)

KeyScope 是用 Rust 開發的 Windows 快速鍵檢測工具。桌面視窗、瀏覽器介面、命令列與五個 MCP 工具共用相同的檢測邏輯。頂部工具列可選擇繁體中文、簡體中文、英文或日文，並可使用淺色、深色或系統主題。

![快速鍵佔用圖與測試結果](assets/preview.png)

## 選擇版本

在「設定 → 系統 → 關於」查看「系統類型」。32 位元 Windows 請下載 x86，64 位元 Windows 請下載 x64。解壓縮整個資料夾，按兩下 **KeyScope.exe** 開啟桌面視窗，或執行 **KeyScope-Web.cmd** 使用預設瀏覽器。

桌面版使用 Microsoft Edge WebView2 Runtime。若初始化失敗，程式會嘗試開啟瀏覽器。若壓縮檔內含 WebView2Loader.dll，請將它與同版本的執行檔放在一起。此版本未經數位簽章。

## 排查快速鍵衝突

1. 點選鍵帽或輸入框，等綠色保護提示出現後再按組合鍵。按 Esc 離開。可能鎖定螢幕或關閉視窗的組合請手動輸入。
2. 切換 Ctrl、Shift、Alt 或 Win，檢視 48 個按鍵的狀態。綠色表示目前可註冊，橘色表示已佔用，灰色代表系統保留或無法判定。藍點表示在設定檔中找到對應項目。
3. 關閉疑似佔用快速鍵的應用程式，保留相同的修飾鍵並按「重新檢測並比較」。檢查有變化的按鍵，或選用最多三組替代建議。

程式會立即釋放成功註冊的快速鍵。Windows 的註冊結果無法指出是哪個處理程序佔用了快速鍵。輸入法、鍵盤攔截程式和應用程式內部仍可能處理這些按鍵。

KeyScope 會讀取 PowerToys、Windows Terminal、VS Code、Cursor、Windsurf 的部分使用者設定及自訂項目。即使程式未執行，設定仍可能存在。檢測不會改寫設定，也不會記錄按鍵歷程。介面僅使用本機 127.0.0.1 的隨機連接埠。

## 來源分析

按「來源分析」檢視設定來源與相關程式的執行狀態。若快速鍵已被佔用，會優先列出符合全域設定且有同名處理程序的候選程式。逐一關閉候選程式後按「重新檢測此鍵」比較結果。自訂設定可用 `process` 指定執行檔名稱。同名程式僅供參考。

## 命令列與 MCP

~~~powershell
.\KeyScope.exe web
.\KeyScope.exe check Ctrl+Shift+A
.\KeyScope.exe map Ctrl+Shift
.\KeyScope.exe conflicts
.\KeyScope.exe suggest Ctrl+Shift+A
.\KeyScope.exe scan
~~~

五個查詢指令會傳回 JSON。按「連接 MCP」複製 stdio 設定，在用戶端以 `mcp` 參數啟動執行檔，即可使用 check_shortcut、probe_layout、suggest_shortcuts、list_shortcuts 和 find_conflicts，無須保持視窗開啟。

## 建置與測試

在 64 位元 Windows 使用 Rust MSVC 工具鏈與 Python 3.11 以上版本建置 32 位元版。

~~~powershell
rustup target add i686-pc-windows-msvc
cargo test --locked --target i686-pc-windows-msvc
cargo build --locked --release --target i686-pc-windows-msvc
python scripts/package.py target/i686-pc-windows-msvc/release dist-x86 --arch x86
~~~

若要建置 64 位元版，請將目標改為 `x86_64-pc-windows-msvc`，使用另一個輸出資料夾及 `--arch x64`。使用 GNU 工具鏈時，請選用相同架構的 WebView2Loader.dll。

## 授權

採用 [MIT 授權條款](LICENSE)。相依套件與 WebView2 SDK 的授權資訊請見[第三方聲明](THIRD-PARTY.md)。

const messages = {
  "仅录入窗口收到的按键，系统快捷键请手动输入。": [
    "Only keys reaching this window are captured. Type system shortcuts manually.",
    "只錄入視窗收到的按鍵，系統快速鍵請手動輸入。",
    "この画面に届くキーのみ入力できます。システムキーは手入力してください。",
  ],
  "macOS 不拦截全局快捷键。点击输入框后按键，按 Esc 退出。请用手动输入检测可能关闭窗口、退出或锁屏的组合。":
    [
      "Global shortcuts are not blocked on macOS. Click the field to record and press Esc to stop. Type shortcuts that close windows, quit apps or lock the screen manually.",
      "macOS 不攔截全域快速鍵。點選輸入框後按鍵，按 Esc 結束。可能關閉視窗、退出或鎖定螢幕的組合請手動輸入。",
      "macOS のグローバルキーはブロックされません。入力欄を選び Esc で終了します。終了・ロックなどのキーは手入力してください。",
    ],
  系统快捷键: ["System shortcut", "系統快速鍵", "システムショートカット"],
  不支持此按键: ["Unsupported key", "不支援此按鍵", "未対応のキー"],
  "请换用其他组合。": [
    "Try a different combination.",
    "請改用其他組合。",
    "別の組み合わせをお試しください。",
  ],
  界面语言: ["Language", "介面語言", "表示言語"],
  自动语言: ["Auto language", "自動語言", "言語を自動選択"],
  外观: ["Appearance", "外觀", "外観"],
  跟随系统: ["System theme", "跟隨系統", "システム"],
  浅色: ["Light", "淺色", "ライト"],
  深色: ["Dark", "深色", "ダーク"],
  保存失败: [
    "Could not save preferences. Changes apply to this window only.",
    "無法儲存偏好設定，變更僅適用於此視窗。",
    "設定を保存できません。このウィンドウのみ変更します。",
  ],
  本机运行: ["Local", "本機執行", "ローカル"],
  桌面模式: ["Desktop", "桌面模式", "デスクトップ"],
  浏览器模式: ["Browser", "瀏覽器模式", "ブラウザー"],
  连接断开: ["Disconnected", "連線中斷", "切断"],
  "本地服务已断开，请重新打开 KeyScope.exe": [
    "Connection lost. Reopen KeyScope.exe.",
    "本機服務已中斷，請重新開啟 KeyScope.exe。",
    "接続が切れました。KeyScope.exe を再起動してください。",
  ],
  "接入 MCP": ["Connect MCP", "連接 MCP", "MCP 連携"],
  快捷键检测: ["Shortcut Inspector", "快速鍵檢測", "ショートカット診断"],
  快捷键清单: ["Bindings", "快速鍵清單", "設定一覧"],
  检测说明: ["Help", "檢測說明", "使い方"],
  "点击输入框或键帽，直接按组合键": [
    "Click the field or keycaps, then press a shortcut",
    "點選輸入框或鍵帽後按組合鍵",
    "入力欄かキーをクリックしてショートカットを入力",
  ],
  快捷键: ["Shortcut", "快速鍵", "キー"],
  手动输入: ["Type", "手動輸入", "手入力"],
  检测: ["Check", "檢測", "確認"],
  检测中: ["Checking…", "檢測中", "確認中"],
  来源分析: ["Inspect sources", "來源分析", "候補を確認"],
  推荐组合: ["Alternatives", "建議組合", "代替候補"],
  快捷键占用图: ["Shortcut map", "快速鍵佔用圖", "キーマップ"],
  选择修饰键: ["Select modifiers", "選擇修飾鍵", "修飾キーを選択"],
  已有配置: ["Configured", "已有設定", "設定あり"],
  点击键帽查看检测结果: [
    "Select a key to inspect",
    "點選鍵帽查看結果",
    "キーを選択して確認",
  ],
  点击按键即可检测组合: [
    "Click a key to check a shortcut",
    "點選按鍵檢測組合",
    "キーをクリックして確認",
  ],
  "48 键": ["48 keys", "48 鍵", "48 キー"],
  重新检测并对比: ["Recheck & compare", "重新檢測並比較", "再確認して比較"],
  "退出疑似占用的应用，再检测一次，查看哪些键恢复可用。": [
    "Close a suspected app and recheck to see which shortcuts become available.",
    "關閉可能佔用的應用程式，再檢測哪些按鍵恢復可用。",
    "候補のアプリを終了して再確認すると、変化したキーが分かります。",
  ],
  请至少保留一个修饰键: [
    "Select at least one modifier",
    "請至少保留一個修飾鍵",
    "修飾キーを一つ以上選択してください",
  ],
  可注册: ["Available", "可註冊", "登録可能"],
  已占用: ["In use", "已佔用", "使用中"],
  系统保留或未知: ["Reserved or unknown", "系統保留或未知", "予約済み・不明"],
  "与上次检测相比，48 个按键没有变化。": [
    "No changes across 48 keys.",
    "與上次相比，48 個按鍵沒有變化。",
    "48 キーに変化はありません。",
  ],
  "未能读取占用状态，请重新检测。": [
    "Could not read status. Try again.",
    "無法讀取狀態，請重新檢測。",
    "状態を取得できません。再確認してください。",
  ],
  导出: ["Export", "匯出", "書き出す"],
  重新扫描: ["Rescan", "重新掃描", "再スキャン"],
  "搜索快捷键、应用或操作": [
    "Search bindings",
    "搜尋快速鍵、應用程式或動作",
    "キー・アプリ・操作を検索",
  ],
  搜索: ["Search", "搜尋", "検索"],
  按应用筛选: ["Filter by app", "依應用程式篩選", "アプリで絞り込む"],
  来源应用: ["App", "來源程式", "アプリ"],
  操作: ["Action", "動作", "操作"],
  作用域: ["Scope", "適用範圍", "範囲"],
  上一页: ["Previous", "上一頁", "前へ"],
  下一页: ["Next", "下一頁", "次へ"],
  "关闭 ×": ["Close ×", "關閉 ×", "閉じる ×"],
  "仅网页录入 · 全局快捷键请用手动输入": [
    "Unprotected · Type global shortcuts manually",
    "保護未啟用，請手動輸入全域快速鍵",
    "保護なし · グローバルキーは手入力してください",
  ],
  "录入中 · 正在开启快捷键保护": [
    "Enabling shortcut protection…",
    "正在啟用快速鍵保護",
    "保護を有効にしています…",
  ],
  "录入中 · 快捷键保护已开启 · Esc 退出": [
    "Protected · Press Esc to finish",
    "錄入中 · 快速鍵保護已啟用 · Esc 結束",
    "保護中 · Esc で終了",
  ],
  "保护已暂停 · 请暂用手动输入": [
    "Protection paused · Use manual entry",
    "保護已暫停，請手動輸入",
    "保護を一時停止中 · 手入力してください",
  ],
  "暂不支持此主键，请换一个组合": [
    "Unsupported key. Try another shortcut.",
    "不支援此主鍵，請換一個組合。",
    "未対応のキーです。別の組み合わせをお試しください。",
  ],
  手动输入快捷键: [
    "Type a shortcut",
    "手動輸入快速鍵",
    "ショートカットを手入力",
  ],
  "用加号连接键名，例如 Ctrl+Shift+A。支持粘贴，按 Enter 检测。": [
    "Join keys with +, as in Ctrl+Shift+A. You can paste. Press Enter to check.",
    "用加號連接鍵名，例如 Ctrl+Shift+A。支援貼上，按 Enter 檢測。",
    "Ctrl+Shift+A のように + でつなぎます。貼り付けて Enter で確認できます。",
  ],
  已被占用: ["In use", "已被佔用", "使用中"],
  "Windows 拒绝重复注册，无法单凭此结果定位进程。": [
    "Windows reports a duplicate registration. The owner is unknown.",
    "Windows 拒絕重複註冊，無法直接確認佔用者。",
    "Windows で登録済みです。使用元は特定できません。",
  ],
  系统保留: ["Reserved", "系統保留", "予約済み"],
  "这是已知的系统或调试器保留组合，建议换一个。": [
    "Reserved by the system or debugger. Choose another shortcut.",
    "系統或偵錯工具保留了此組合，請換一個。",
    "システムまたはデバッガーの予約キーです。別のキーを選んでください。",
  ],
  当前可注册: ["Available", "目前可註冊", "登録可能"],
  "Windows 允许临时注册，检测后已释放。": [
    "Windows accepted the test registration. It was released immediately.",
    "Windows 允許暫時註冊，檢測後已釋放。",
    "一時登録に成功し、すぐに解除しました。",
  ],
  未探测单键: ["Single key skipped", "未檢測單鍵", "単独キーは対象外"],
  "请添加修饰键，例如 Ctrl 或 Alt。": [
    "Add a modifier such as Ctrl or Alt.",
    "請加入 Ctrl 或 Alt 等修飾鍵。",
    "Ctrl や Alt などの修飾キーを追加してください。",
  ],
  未能判定: ["Unknown", "無法判定", "判定不能"],
  "Windows 返回错误码": ["Windows error", "Windows 錯誤碼", "Windows エラー"],
  不支持此系统: ["Unsupported OS", "不支援此系統", "未対応の OS"],
  "请在 Windows 上运行。": [
    "Run on Windows.",
    "請在 Windows 上執行。",
    "Windows で実行してください。",
  ],
  请检查键名: ["Check key names", "請檢查鍵名", "キー名を確認"],
  "请输入英文键名，例如 Ctrl+Shift+A": [
    "Use English key names such as Ctrl+Shift+A",
    "請輸入英文鍵名，例如 Ctrl+Shift+A",
    "Ctrl+Shift+A のように英語のキー名を入力してください",
  ],
  修饰键重复: ["Duplicate modifier", "修飾鍵重複", "修飾キーが重複しています"],
  "仅支持一个主键，不支持连续组合键": [
    "Use a single main key. Chords are unsupported.",
    "只支援一個主鍵，不支援連續組合鍵",
    "主キーは一つだけ指定できます",
  ],
  "请提供主键，例如 Ctrl+Shift+A": [
    "Add a main key, as in Ctrl+Shift+A",
    "請提供主鍵，例如 Ctrl+Shift+A",
    "Ctrl+Shift+A のように主キーを追加してください",
  ],
  不支持的键: ["Unsupported key", "不支援的按鍵", "未対応のキー"],
  未找到可用的替代组合: [
    "No alternatives found",
    "找不到可用的替代組合",
    "代替候補はありません",
  ],
  全部: ["All", "全部", "すべて"],
  全局: ["Global", "全域", "全体"],
  应用内: ["In-app", "程式內", "アプリ内"],
  潜在冲突: ["Conflicts", "潛在衝突", "競合候補"],
  未发现涉及全局快捷键的重复配置: [
    "No duplicate global bindings found",
    "未發現涉及全域快速鍵的重複設定",
    "全体に影響する重複設定はありません",
  ],
  没有符合条件的快捷键: [
    "No matching shortcuts",
    "沒有符合條件的快速鍵",
    "一致するキーはありません",
  ],
  "共 {0} 条记录": ["Bindings · {0}", "共 {0} 筆記錄", "{0} 件"],
  全部应用: ["All apps", "所有程式", "全アプリ"],
  "{0} 个应用 · {1} 更新": [
    "Apps · {0} · Updated {1}",
    "{0} 個程式 · {1} 更新",
    "{0} アプリ · {1} 更新",
  ],
  "已读取 {0} · 跳过 {1} 条。配置记录不等于运行时占用。": [
    "Sources · {0} · Skipped {1}. Settings alone do not prove ownership.",
    "已讀取 {0} · 略過 {1} 筆。設定無法證明實際佔用。",
    "読込元 · {0} · {1} 件を除外。設定だけでは使用元を特定できません。",
  ],
  已更新快捷键清单: [
    "Bindings refreshed",
    "已更新快速鍵清單",
    "一覧を更新しました",
  ],
  "已导出完整清单，共 {0} 条": [
    "Exported all bindings ({0})",
    "已匯出完整清單，共 {0} 筆",
    "全 {0} 件を書き出しました",
  ],
  复制配置: ["Copy configuration", "複製設定", "設定をコピー"],
  已复制: ["Copied", "已複製", "コピーしました"],
  请手动复制: ["Copy manually", "請手動複製", "手動でコピーしてください"],
  如何理解检测结果: ["How to read results", "如何解讀檢測結果", "結果の見方"],
  "点输入框，等绿色保护提示后再按组合键。Esc 或失焦会结束录入。危险组合请手动输入。":
    [
      "Focus the field and wait for the green protection message. Esc or losing focus stops capture. Type disruptive shortcuts manually.",
      "點選輸入框，等綠色保護提示後再按組合鍵。Esc 或移開焦點會停止錄入。危險組合請手動輸入。",
      "入力欄を選択し、緑の保護表示を待ちます。Esc またはフォーカス移動で解除します。危険なキーは手入力してください。",
    ],
  "可注册表示短暂注册成功后已释放。系统、输入法或应用仍可能处理按键。": [
    "Successful registrations are immediately released. Windows, input methods and apps can still handle the keys.",
    "暫時註冊成功後立即釋放。系統、輸入法或應用程式仍可能處理按鍵。",
    "一時登録はすぐに解除します。OS、入力方式、アプリがキーを処理する場合があります。",
  ],
  "清单只读取受支持的用户配置。多条声明中至少包含一条全局配置时，标为潜在冲突。":
    [
      "Only supported user bindings are scanned. Duplicate bindings with a global entry are flagged as potential conflicts.",
      "只讀取支援的使用者設定。重複設定含全域項目時標為潛在衝突。",
      "対応するユーザー設定のみを読み込みます。全体設定を含む重複は競合候補です。",
    ],
  "请将以下配置合并到支持 stdio 的客户端。已有 mcpServers 时只添加 keyscope 项。":
    [
      "Add this configuration to a stdio client. If mcpServers exists, merge only the keyscope entry.",
      "請在支援 stdio 的用戶端合併以下設定。已有 mcpServers 時只加入 keyscope 項。",
      "stdio 対応クライアントに設定を追加します。既存の mcpServers には keyscope だけを追加してください。",
    ],
  "客户端可查询快捷键、操作和相关进程的运行线索，无需打开此窗口。": [
    "The client can query shortcuts, actions and matching app status without this window.",
    "用戶端可查詢快速鍵、動作與相關程式狀態，無須開啟此視窗。",
    "この画面を閉じてもクライアントからキー、操作、関連アプリの状態を調べられます。",
  ],
  "同名进程和配置只提供线索，无法确认占用者。": [
    "A matching process and binding are clues. They cannot prove ownership.",
    "同名處理程序與設定僅供參考，無法確認佔用者。",
    "同名のプロセスや設定だけでは使用元を特定できません。",
  ],
  "优先排查 {0}": ["Check {0} first", "優先排查 {0}", "まず {0} を確認"],
  "匹配配置 · {0}": ["Configured in {0}", "符合設定 · {0}", "設定元 · {0}"],
  "未发现匹配的全局配置。": [
    "No matching global binding found.",
    "找不到相符的全域設定。",
    "一致する全体設定はありません。",
  ],
  "未找到相关配置。": [
    "No matching settings.",
    "找不到相關設定。",
    "一致する設定はありません。",
  ],
  "只匹配到应用内配置。": [
    "Only in-app bindings match.",
    "只符合程式內設定。",
    "アプリ内設定のみ一致しました。",
  ],
  运行中: ["Running", "執行中", "実行中"],
  未检测到: ["Not detected", "未偵測到", "未検出"],
  状态未知: ["Status unknown", "狀態未知", "状態不明"],
  优先排查: ["Check first", "優先排查", "優先候補"],
  "逐个退出疑似应用，再次检测此快捷键。": [
    "Close suspected apps one at a time and recheck this shortcut.",
    "逐一關閉疑似程式，再次檢測此快速鍵。",
    "候補のアプリを一つずつ終了して再確認してください。",
  ],
  重新检测此键: ["Recheck shortcut", "重新檢測此鍵", "このキーを再確認"],
  "上次 {0} → 现在 {1}": [
    "Previous · {0} → Now · {1}",
    "上次 {0} → 目前 {1}",
    "前回 {0} → 今回 {1}",
  ],
  来源: ["Source", "來源", "設定元"],
  "有 {0} 个配置源读取异常": [
    "Source warnings · {0}",
    "有 {0} 個設定來源讀取異常",
    "読込時の警告 · {0} 件",
  ],
  高级粘贴: ["Advanced paste", "進階貼上", "高度な貼り付け"],
  粘贴为纯文本: [
    "Paste as plain text",
    "貼上純文字",
    "プレーンテキストで貼り付け",
  ],
  文件预览: ["Preview file", "預覽檔案", "ファイルをプレビュー"],
  取色器: ["Color picker", "色彩選擇器", "色の選択"],
  文本提取器: ["Text extractor", "文字擷取器", "テキスト抽出"],
  屏幕标尺: ["Screen ruler", "螢幕尺規", "画面定規"],
  鼠标荧光笔: ["Mouse highlighter", "滑鼠螢光筆", "マウス強調"],
  鼠标跳转: ["Mouse jump", "滑鼠跳躍", "マウスジャンプ"],
  快捷键指南: ["Shortcut guide", "快速鍵指南", "ショートカットガイド"],
  快速启动: ["Launcher", "快速啟動", "ランチャー"],
  分区编辑器: ["Zone editor", "區域編輯器", "ゾーン編集"],
  显示器旋转: ["Rotate display", "旋轉顯示器", "画面を回転"],
  下一个窗口: ["Next window", "下一個視窗", "次のウィンドウ"],
  上一个窗口: ["Previous window", "上一個視窗", "前のウィンドウ"],
  置顶窗口: ["Always on top", "視窗置頂", "常に手前に表示"],
  仅在相应模块内生效: [
    "Only in this module",
    "僅在此模組生效",
    "このモジュール内のみ",
  ],
};
const root = document.documentElement;
const mac = root.dataset.platform === "macos";
const appHost = mac
  ? window.webkit?.messageHandlers?.saveBindings
  : window.chrome?.webview;
const [initialLanguage, initialTheme] = root.dataset.prefs.split("/");
const dark = matchMedia("(prefers-color-scheme: dark)");
function applyTheme(mode) {
  root.dataset.theme =
    mode === "system" ? (dark.matches ? "dark" : "light") : mode;
}
applyTheme(initialTheme);
function languageFor(code) {
  if (code !== "auto") return code;
  if (/^zh-(TW|HK|MO|Hant)/i.test(navigator.language)) return "zh-TW";
  if (navigator.language.startsWith("zh")) return "zh-CN";
  if (navigator.language.startsWith("ja")) return "ja";
  return "en";
}
root.lang = languageFor(initialLanguage);
function t(key, ...args) {
  const index = ["en", "zh-TW", "ja"].indexOf(root.lang);
  const text = messages[key]?.[index] ?? key;
  const localized = mac
    ? text
        .replaceAll("Windows", "macOS")
        .replaceAll("KeyScope.exe", "KeyScope")
        .replaceAll("Ctrl+Shift+A", "Cmd+Shift+A")
        .replace(/\bAlt\b/g, "Option")
    : text;
  return localized.replace(/\{(\d+)\}/g, (match, n) => args[n] ?? match);
}
function bindAppearance(update) {
  const language = document.getElementById("language"),
    theme = document.getElementById("theme");
  language.value = initialLanguage;
  theme.value = initialTheme;
  const labels = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const node = walker.currentNode,
      key = node.textContent.trim();
    if (Object.hasOwn(messages, key))
      labels.push(() => (node.textContent = t(key)));
  }
  for (const attr of ["aria-label", "placeholder"]) {
    for (const node of document.querySelectorAll("[" + attr + "]")) {
      const key = node.getAttribute(attr);
      labels.push(() => node.setAttribute(attr, t(key)));
    }
  }
  function translate() {
    root.lang = languageFor(language.value);
    document.title = "KeyScope · " + t("快捷键检测");
    labels.forEach((render) => render());
  }
  translate();
  let pending = Promise.resolve();
  function save() {
    const path = "appearance/" + language.value + "/" + theme.value;
    pending = pending
      .then(async () => {
        const response = await fetch(path, {
          method: "POST",
          headers: { "X-KeyScope": "focus" },
        });
        if (!(await response.json()).saved) throw Error();
      })
      .catch(() => toast(t("保存失败")));
  }
  language.onchange = () => {
    translate();
    update();
    save();
  };
  theme.onchange = () => {
    applyTheme(theme.value);
    save();
  };
  dark.addEventListener("change", () => applyTheme(theme.value));
  window.addEventListener("languagechange", () => {
    if (language.value === "auto") {
      translate();
      update();
    }
  });
}

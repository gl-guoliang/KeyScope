# KeyScope

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md)

[macOS 14 以降のユニバーサルベータ版](mac/README.md) · Apple Silicon と Intel に対応。アドホック署名のみで、Apple の公証は受けていません。以下は Windows v0.3.0 の説明です。

[Windows 32 ビット版（x86）](https://github.com/gl-guoliang/KeyScope/releases/download/v0.3.0/KeyScope-0.3.0-win-x86.zip) · [Windows 64 ビット版（x64）](https://github.com/gl-guoliang/KeyScope/releases/download/v0.3.0/KeyScope-0.3.0-win-x64.zip)

Windows キーボードショートカットの競合を検出するツールです。Rust 製で、デスクトップウィンドウ、ローカルブラウザ UI、CLI、MCP ツールの 5 つが同じエンジンを共有します。

![対話型キーボードマップと登録結果（サンプル設定）](assets/preview.png)

## 特徴

- **48 キーの占有マップ**: Ctrl、Shift、Alt、Win を切り替えて、各キーの登録可否を一度に確認できます。
- **比較再検出**: 競合の疑いがあるアプリを閉じたあと、同じ修飾キーの組み合わせで再検出すると、変化したキーがハイライトされます。
- **代替候補の提案**: 検出に成功した組み合わせから、最大 3 つの代替キーを提示します。
- **設定の読み込み**: PowerToys、Windows Terminal、VS Code、Cursor、Windsurf のユーザー設定と、任意のユーザー項目を読み込みます。
- **5 つの MCP ツール**: check_shortcut、probe_layout、suggest_shortcuts、list_shortcuts、find_conflicts。stdio で動作し、UI を開かなくて構いません。
- **プライバシー重視**: 画面は 127.0.0.1 のランダムポートで提供され、リソースは埋め込みです。テレメトリやアップロードの API はありません。

## Windows で実行

「設定 → システム → バージョン情報」でシステムの種類を確認してください。32 ビット版 Windows では x86、64 ビット版では x64 を選びます。上部で日本語・英語・簡体字中国語・繁体字中国語を選べます。外観はライト、ダーク、システムに対応しています。

アーカイブ全体を展開します。**KeyScope.exe** をダブルクリックするとデスクトップウィンドウ、**KeyScope-Web.cmd** をダブルクリックするとブラウザで開きます。GNU ビルドでは WebView2Loader.dll を実行ファイルと同じフォルダに置いてください。デスクトップ版は Microsoft Edge WebView2 Runtime を使用し、初期化に失敗した場合はブラウザへ自動的にフォールバックします。このビルドは署名されていません。

1. 大きなキーキャップまたはショートカット欄をクリックします。緑の保護メッセージが出る前にグローバルショートカットをテストしないでください。終了は Esc です。影響の大きい組み合わせは手入力を使ってください。
2. マップで修飾キーとキーをクリックします。緑は登録成功、オレンジは重複登録、グレーは予約キーまたは判定不能です。青い点は設定項目を示します。
3. 競合が疑われるアプリを閉じてから、同じ修飾キーの組み合わせで比較を実行します。代替候補を選ぶか、一致した設定項目を確認してください。

プローブが成功するとすぐに解放されます。登録だけではプロセスの特定や、キーボードフック、入力メソッド、アプリ内ハンドラーの排除はできません。設定の一致はアプリが閉じている間に存在することもあります。UI は必要時に設定を再スキャンします。対応ソースと例は各言語の README を参照してください。

## 使用元の候補を調べる

「候補を確認」で設定元と実行状況を確認できます。使用中のキーは、全体設定と実行中のプロセス名が一致したアプリを優先して表示します。候補を一つずつ終了し、「このキーを再確認」で結果を比較してください。カスタム設定では `process` に実行ファイル名を指定できます。名前の一致だけでは使用元を特定できません。

## CLI と MCP

```powershell
.\KeyScope.exe web
.\KeyScope.exe check Ctrl+Shift+A
.\KeyScope.exe map Ctrl+Shift
.\KeyScope.exe conflicts
.\KeyScope.exe suggest Ctrl+Shift+A
.\KeyScope.exe scan
```

5 つのクエリコマンドは JSON を返します。MCP では **MCP 連携**（UI 右上）からローカルの stdio 設定をコピーします。実行ファイルへの引数は **mcp** が 1 つです。クライアントから check_shortcut、probe_layout、suggest_shortcuts、list_shortcuts、find_conflicts を呼び出せます。GUI を開く必要はありません。

## ビルドとテスト

Windows x64 と MSVC ツールチェーンの stable Rust を使ってください。src 内の UI アセットはコンパイル時に埋め込まれます。テストは一時的にショートカットを登録・解放し、分離された設定フィクスチャを使用します。

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
python scripts/package.py target/release dist
```

任意の packaging ステップには Python 3.11+ と新しい出力フォルダが必要です。GNU ツールチェーンの場合は、ロックされた webview2-com-sys クレートから対象アーキテクチャ用の WebView2Loader.dll を PATH とビルド済み実行ファイルの横に置いてください。UI 回帰テストには Python Playwright と Edge が必要で、インタラクティブな Windows デスクトップで次を実行します。

```powershell
python -X utf8 tests/ui.py dist/KeyScope.exe
```

### 64 ビット版 Windows で 32 ビット版をビルド

~~~powershell
rustup target add i686-pc-windows-msvc
cargo test --locked --target i686-pc-windows-msvc
cargo build --locked --release --target i686-pc-windows-msvc
python scripts/package.py target/i686-pc-windows-msvc/release dist-x86 --arch x86
~~~

64 ビット版には `x86_64-pc-windows-msvc` と `--arch x64` を指定し、別のフォルダーに出力してください。

## ライセンス

[MIT](LICENSE)。依存関係と WebView2 SDK の条項は [third-party notices](THIRD-PARTY.md) を参照してください。

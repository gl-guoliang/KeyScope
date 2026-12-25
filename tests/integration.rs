use serde_json::Value;
#[cfg(windows)]
use serde_json::json;
#[cfg(windows)]
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
#[cfg(windows)]
fn isolate_profiles_and_report_only_relevant_conflicts() {
    let base = std::env::temp_dir().join(format!(
        "keyscope-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&base).unwrap();
    let save = |file: &str, body: &str| {
        let p = base.join(file);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    };
    save(
        "Code/User/keybindings.json",
        r#"[
 // A user shortcut
 {"key":"ctrl+shift+a","command":"editor.action.selectAll","when":"editorTextFocus"},
 {"key":"ctrl+k ctrl+c","command":"unhandled"},
 ]"#,
    );
    save(
        "Microsoft/PowerToys/settings.json",
        r#"{"enabled":{"Peek":true,"TextExtractor":false,"FindMyMouse":true}}"#,
    );
    save(
        "Microsoft/PowerToys/Peek/settings.json",
        r#"{"properties":{"ActivationShortcut":{"ctrl":true,"shift":true,"code":65},"DefaultActivationShortcut":{"ctrl":true,"code":32}}}"#,
    );
    save(
        "Microsoft/PowerToys/TextExtractor/settings.json",
        r#"{"properties":{"ActivationShortcut":{"ctrl":true,"shift":true,"code":65}}}"#,
    );
    save(
        "Microsoft/PowerToys/FindMyMouse/settings.json",
        r#"{"properties":{"activation_method":{"value":0},"activation_shortcut":{"ctrl":true,"code":65}}}"#,
    );
    save("Cursor/User/keybindings.json", "{bad");
    save(
        "KeyScope/bindings.json",
        r#"[{"app":"MyTool","global":true,"key":"Shift+Ctrl+A","action":"Capture"}]"#,
    );
    let exec = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_keyscope"))
            .args(args)
            .env("APPDATA", &base)
            .env("LOCALAPPDATA", &base)
            .output()
            .unwrap();
        assert!(out.status.success());
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let v = exec(&["scan"]);
    assert_eq!(v["possibleConflicts"], json!(["Ctrl+Shift+A"]));
    assert_eq!(v["bindings"].as_array().unwrap().len(), 3);
    assert_eq!(v["warnings"].as_array().unwrap().len(), 1);
    assert_eq!(v["skipped"], 1);
    assert_eq!(exec(&["conflicts"])["groups"][0]["matches"], v["bindings"]);
    let check = exec(&["check", "Shift+Ctrl+A"]);
    assert_eq!(check["matches"], v["bindings"]);
    assert!(
        check["suggestions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| x != "Ctrl+Shift+A")
    );
    let map = exec(&["map", "Ctrl+Shift"]);
    let keys = map["keys"].as_array().unwrap();
    assert_eq!(keys.len(), 48);
    assert_eq!(keys.iter().filter(|k| k["declared"] == true).count(), 1);
    // A repeated action separated by another declaration used to survive dedup().
    save(
        "KeyScope/bindings.json",
        r#"[
        {"app":"Tool","global":true,"key":"Ctrl+Shift+K","action":"First"},
        {"app":"Tool","global":true,"key":"Ctrl+Shift+K","action":"Other"},
        {"app":"Tool","global":true,"key":"Shift+Ctrl+K","action":"First"},
        {"app":"Tool","global":true,"key":"Ctrl+Alt+K","action":"Third"}
    ]"#,
    );
    let k = exec(&["check", "Ctrl+Shift+K"]);
    assert_eq!(k["matches"].as_array().unwrap().len(), 2);
    let response = exec(&["check", "Ctrl+K"]);
    let alternatives = response["suggestions"].as_array().unwrap();
    let unique: std::collections::BTreeSet<_> =
        alternatives.iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(alternatives.len(), unique.len());
    assert!(!unique.contains("Ctrl+Shift+K") && !unique.contains("Ctrl+Alt+K"));
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn mcp_stdio() {
    let mut proc = Command::new(env!("CARGO_BIN_EXE_keyscope"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    proc.stdin.take().unwrap().write_all(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"check_shortcut","arguments":{"shortcut":"bad key"}}}
"#).unwrap();
    let text = String::from_utf8(proc.wait_with_output().unwrap().stdout).unwrap();
    let rows = text
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[1]["result"]["tools"].as_array().unwrap().len(), 5);
    assert_eq!(rows[2]["result"]["isError"], true);
}

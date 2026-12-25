use crate::key::Key;
use serde_json::{Value as V, json};
#[cfg(windows)]
use std::env;
use std::{collections::BTreeMap, fs, path::Path};

pub fn read(p: &Path) -> Result<V, String> {
    if fs::metadata(p).map_err(|e| e.to_string())?.len() > 4 * 1024 * 1024 {
        return Err("超过 4 MiB".into());
    }
    let s = fs::read_to_string(p).map_err(|e| e.to_string())?;
    jsonc_parser::parse_to_serde_value(s.trim_start_matches('\u{feff}'), &Default::default())
        .map_err(|_| "JSON 解析失败".to_string())?
        .ok_or("空文件".into())
}
#[derive(Default)]
pub struct Scan {
    pub rows: Vec<V>,
    pub notes: Vec<String>,
    pub sources: Vec<String>,
    pub skipped: usize,
}
fn txt(v: &V) -> &str {
    v.as_str().unwrap_or("")
}
#[cfg(any(windows, test))]
fn local_module_key(module: &str, field: &str) -> bool {
    matches!(
        (module, field),
        (
            "PowerToys Run",
            "open_file_location"
                | "copy_path_location"
                | "open_console"
                | "open_file_in_terminal"
                | "run_as_administrator"
        )
    )
}
impl Scan {
    fn load(&mut self, path: &Path, src: &str) -> Option<V> {
        if !path.is_file() {
            return None;
        }
        match read(path) {
            Ok(v) => {
                if !self.sources.iter().any(|s| s == src) {
                    self.sources.push(src.into())
                }
                Some(v)
            }
            Err(e) => {
                self.notes.push(format!("{src} · {e}"));
                None
            }
        }
    }
    fn add(
        &mut self,
        app: &str,
        action: &str,
        key: Option<String>,
        global: bool,
        when: &str,
        source: &str,
    ) {
        if let Some(key) = key {
            let row = json!({"app":app,"action":action,"shortcut":key,"scope":if global{"global"}else{"local"},"when":when,"source":source});
            self.rows.push(row)
        } else {
            self.skipped += 1
        }
    }
    #[cfg(any(windows, test))]
    fn toys(&mut self, module: &str, v: &V, field: &str) {
        if let Some(n) = v["code"].as_u64().filter(|_| v["ctrl"].is_boolean()) {
            if n > 0 {
                let mut m = 0;
                for (k, b) in [("win", 8), ("shift", 4), ("alt", 1), ("ctrl", 2)] {
                    if v[k] == true {
                        m |= b
                    }
                }
                let label = match (module, field) {
                    ("AdvancedPaste", "advanced-paste-ui-hotkey") => "高级粘贴",
                    ("AdvancedPaste", "paste-as-plain-hotkey") => "粘贴为纯文本",
                    ("Peek", _) => "文件预览",
                    ("ColorPicker", _) => "取色器",
                    ("TextExtractor", _) => "文本提取器",
                    ("Measure Tool", _) => "屏幕标尺",
                    ("MouseHighlighter", _) => "鼠标荧光笔",
                    ("MouseJump", _) => "鼠标跳转",
                    ("Shortcut Guide", _) => "快捷键指南",
                    ("PowerToys Run", "open_powerlauncher") => "快速启动",
                    ("FancyZones", "fancyzones_editor_hotkey") => "分区编辑器",
                    ("FancyZones", "fancyzones_monitorRotation_hotkey") => "显示器旋转",
                    ("FancyZones", "fancyzones_nextTab_hotkey") => "下一个窗口",
                    ("FancyZones", "fancyzones_prevTab_hotkey") => "上一个窗口",
                    ("AlwaysOnTop", "hotkey") => "置顶窗口",
                    _ => field,
                };
                self.add(
                    "PowerToys",
                    &format!("{module} · {label}"),
                    u32::try_from(n).ok().and_then(|n| Key(m, n).label()),
                    !local_module_key(module, field),
                    if local_module_key(module, field) {
                        "仅在相应模块内生效"
                    } else {
                        ""
                    },
                    "PowerToys",
                )
            }
        } else if let Some(obj) = v.as_object() {
            for (k, child) in obj {
                if !k.to_ascii_lowercase().starts_with("default") {
                    self.toys(module, child, if k == "value" { field } else { k });
                }
            }
        } else if let Some(arr) = v.as_array() {
            for child in arr {
                self.toys(module, child, field)
            }
        }
    }
    fn bindings(&mut self, app: &str, v: &V) {
        let custom = app == "KeyScope";
        let entries = match app {
            "Terminal" => v["keybindings"]
                .as_array()
                .or_else(|| v["actions"].as_array()),
            _ => v.as_array(),
        };
        let Some(entries) = entries else {
            self.notes.push(format!("{app} · 未识别的配置结构"));
            return;
        };
        for item in entries {
            let action = [
                &item["action"],
                &item["id"],
                &item["command"],
                &item["command"]["action"],
            ]
            .into_iter()
            .find_map(V::as_str)
            .unwrap_or("");
            if action.is_empty() || action == "unbound" || action.starts_with('-') {
                continue;
            }
            let key = if app == "Terminal" {
                &item["keys"]
            } else {
                &item["key"]
            };
            let keys = key
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or(std::slice::from_ref(key));
            for s in keys {
                let before = self.rows.len();
                let a = if custom {
                    item["app"].as_str().unwrap_or(app)
                } else {
                    app
                };
                self.add(
                    a,
                    action,
                    Key::parse(txt(s)).ok().and_then(Key::label),
                    custom && item["global"] == true,
                    txt(&item["when"]),
                    app,
                );
                if custom
                    && self.rows.len() > before
                    && let Some(name) = item["process"].as_str()
                    && name.len() <= 255
                    && !name.trim().is_empty()
                    && (cfg!(target_os = "macos")
                        || (name.len() > 4 && name.to_ascii_lowercase().ends_with(".exe")))
                    && !name.contains(['/', '\\', ':'])
                {
                    self.rows[before]["process"] = json!(name);
                }
            }
        }
    }
    #[cfg(windows)]
    pub fn collect(local: &Path, roam: &Path) -> Self {
        let mut out = Self::default();
        let root = local.join("Microsoft/PowerToys");
        if let Some(cfg) = out.load(&root.join("settings.json"), "PowerToys")
            && let Some(enabled) = cfg["enabled"].as_object()
        {
            for (module, on) in enabled {
                if on != true
                    || !module
                        .chars()
                        .all(|c| c.is_alphanumeric() || " -_".contains(c))
                {
                    continue;
                }
                if let Some(v) = out.load(&root.join(module).join("settings.json"), "PowerToys") {
                    if module == "FindMyMouse" && v["properties"]["activation_method"]["value"] == 0
                    {
                        continue; // Double Ctrl activation leaves a dormant shortcut in settings.
                    }
                    out.toys(module, &v["properties"], "shortcut");
                }
            }
        }
        for (app, path) in [
            ("VS Code", roam.join("Code/User/keybindings.json")),
            ("Cursor", roam.join("Cursor/User/keybindings.json")),
            ("Windsurf", roam.join("Windsurf/User/keybindings.json")),
            (
                "Terminal",
                local.join(
                    "Packages/Microsoft.WindowsTerminal_8wekyb3d8bbwe/LocalState/settings.json",
                ),
            ),
            (
                "Terminal",
                local.join("Microsoft/Windows Terminal/settings.json"),
            ),
            ("KeyScope", roam.join("KeyScope/bindings.json")),
        ] {
            if let Some(v) = out.load(&path, app) {
                out.bindings(app, &v)
            }
        }
        out.sorted()
    }
    fn sorted(mut self) -> Self {
        self.rows.sort_by(|a, b| {
            txt(&a["shortcut"])
                .cmp(txt(&b["shortcut"]))
                .then_with(|| txt(&a["app"]).cmp(txt(&b["app"])))
                .then_with(|| txt(&a["action"]).cmp(txt(&b["action"])))
                .then_with(|| txt(&a["scope"]).cmp(txt(&b["scope"])))
                .then_with(|| txt(&a["when"]).cmp(txt(&b["when"])))
                .then_with(|| txt(&a["source"]).cmp(txt(&b["source"])))
                .then_with(|| txt(&a["process"]).cmp(txt(&b["process"])))
        });
        self.rows.dedup();
        self
    }
    #[cfg(target_os = "macos")]
    pub fn current() -> Self {
        let mut out = Self::default();
        if let Some(keys) = crate::macos::symbolic() {
            out.sources.push("macOS".into());
            for key in keys {
                out.add("macOS", "System shortcut", key.label(), true, "", "macOS");
            }
        } else {
            out.notes
                .push("macOS · Cannot read system shortcuts".into());
        }
        if let Some(base) = crate::macos::support() {
            for (app, relative) in [
                ("VS Code", "Code/User/keybindings.json"),
                ("Cursor", "Cursor/User/keybindings.json"),
                ("Windsurf", "Windsurf/User/keybindings.json"),
                ("KeyScope", "KeyScope/bindings.json"),
            ] {
                if let Some(v) = out.load(&base.join(relative), app) {
                    out.bindings(app, &v);
                }
            }
        } else {
            out.notes.push("Missing home directory".into());
        }
        out.sorted()
    }
    #[cfg(windows)]
    pub fn current() -> Self {
        let (Some(l), Some(r)) = (env::var_os("LOCALAPPDATA"), env::var_os("APPDATA")) else {
            return Self {
                notes: vec!["未找到 Windows 配置目录".into()],
                ..Self::default()
            };
        };
        Self::collect(Path::new(&l), Path::new(&r))
    }
    pub fn report(&self) -> V {
        let mut counts = BTreeMap::new();
        for row in &self.rows {
            let e = counts.entry(txt(&row["shortcut"])).or_insert((0, false));
            e.0 += 1;
            e.1 |= row["scope"] == "global";
        }
        let risks: Vec<_> = counts
            .iter()
            .filter(|(_, v)| v.0 > 1 && v.1)
            .map(|(k, _)| k)
            .collect();
        json!({"sources":self.sources,"bindings":self.rows,"warnings":self.notes,"skipped":self.skipped,"possibleConflicts":risks,"note":"配置声明不代表实际占用。只有至少一个为全局的重复配置才标作潜在冲突。"})
    }
    fn probe(&self, key: Key) -> V {
        #[cfg(target_os = "macos")]
        if self
            .rows
            .iter()
            .any(|r| r["source"] == "macOS" && key.label().as_deref() == r["shortcut"].as_str())
        {
            return json!({"state":"reserved","source":"macOS"});
        }
        key.probe()
    }
    pub fn layout(&self, s: &str) -> Result<V, String> {
        let Key(m, _) = Key::parse(&format!("{s}+A"))?;
        let mut slots = vec![];
        for vk in (48..=57).chain(65..=90).chain(112..=123) {
            let k = Key(m, vk);
            let shortcut = k.label().unwrap();
            let declared = self.rows.iter().any(|r| r["shortcut"] == shortcut);
            slots.push(json!({"key":Key(0,vk).label(),"shortcut":shortcut,"probe":self.probe(k),"declared":declared}));
        }
        Ok(
            json!({"keys":slots,"warnings":self.notes,"note":"逐键临时注册并释放。不表示快捷键一定生效，不能确定占用进程。"}),
        )
    }
    pub fn analyze(&self, s: &str) -> Result<V, String> {
        let k = Key::parse(s)?;
        let key = k.label().unwrap();
        let matches: Vec<_> = self.rows.iter().filter(|r| r["shortcut"] == key).collect();
        let probe = self.probe(k);
        let mut suggestions = Vec::new();
        let mut visited = std::collections::BTreeSet::new();
        for vk in [k.1, 75, 74, 85, 89, 71, 66, 82, 84] {
            if !visited.insert(vk) {
                continue;
            }
            #[cfg(windows)]
            let choices = [6, 3, 5, 7];
            #[cfg(target_os = "macos")]
            let choices = [12, 9, 10, 13];
            for mods in choices {
                let next = Key(mods, vk);
                let label = next.label().unwrap();
                if next == k || self.rows.iter().any(|r| r["shortcut"] == label) {
                    continue;
                }
                if next.probe()["state"] == "available" {
                    suggestions.push(label)
                }
                if suggestions.len() == 3 {
                    break;
                }
            }
            if suggestions.len() == 3 {
                break;
            }
        }
        let evidence = crate::evidence::analyze(&matches, &probe);
        Ok(
            json!({"shortcut":key,"probe":probe,"matches":matches,"evidence":evidence,"suggestions":suggestions,"warnings":self.notes,"skipped":self.skipped,"note":"探测成功后立即释放。配置和同名进程仅供排查，无法确认占用者。"}),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_process_is_optional_and_must_be_a_basename() {
        let mut scan = Scan::default();
        scan.bindings(
            "KeyScope",
            &json!([
                {"key":"ctrl+k","app":"Tool","action":"Run","process":"Tool.exe"},
                {"key":"ctrl+r","app":"Tool","action":"Test","process":"C:\\Tools\\Tool.exe"},
                {"key":"ctrl+s","app":"Tool","action":"Short","process":".exe"}
            ]),
        );
        assert_eq!(scan.rows[0]["process"], "Tool.exe");
        assert!(scan.rows[1].get("process").is_none());
        #[cfg(windows)]
        assert!(scan.rows[2].get("process").is_none());
    }
    #[test]
    fn conflicts() {
        let mut s = Scan::default();
        s.bindings("VS Code",&json!([{"key":"ctrl+space","command":"a","when":"editorFocus"},{"key":"ctrl+space","command":"-b"},{"key":"ctrl+k ctrl+a","command":"chord"}]));
        s.bindings(
            "Terminal",
            &json!({"keybindings":[{"keys":"ctrl+space","id":"b"}]}),
        );
        assert_eq!(s.rows.len(), 2);
        assert_eq!(s.skipped, 1);
        assert_eq!(s.report()["possibleConflicts"], json!([]));
        s.toys("Peek",&json!({"DefaultActivationShortcut":{"ctrl":true,"code":32},"ActivationShortcut":{"value":{"code":32,"ctrl":true}}}),"");
        assert_eq!(s.rows.len(), 3);
        assert_eq!(s.report()["possibleConflicts"], json!(["Ctrl+Space"]));
    }
}

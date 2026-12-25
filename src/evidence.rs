//! Only compare names associated with matching bindings. Never return a process list.
use serde_json::{Value, json};
use std::collections::BTreeSet;
#[cfg(windows)]
use windows_sys::Win32::{
    Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
    System::Diagnostics::ToolHelp::*,
};

#[cfg(target_os = "macos")]
fn executable(row: &Value) -> Option<&str> {
    match row["source"].as_str()? {
        "KeyScope" => row["process"].as_str(),
        _ => None,
    }
}
#[cfg(target_os = "macos")]
fn running_names(wanted: &BTreeSet<&str>) -> Option<BTreeSet<String>> {
    Some(
        wanted
            .iter()
            .filter(|name| crate::macos::running(name))
            .map(|s| s.to_string())
            .collect(),
    )
}
#[cfg(windows)]
fn executable(row: &Value) -> Option<&str> {
    match row["source"].as_str()? {
        "PowerToys" => Some("PowerToys.exe"),
        "VS Code" => Some("Code.exe"),
        "Cursor" => Some("Cursor.exe"),
        "Windsurf" => Some("Windsurf.exe"),
        "Terminal" => Some("WindowsTerminal.exe"),
        "KeyScope" => row["process"].as_str(),
        _ => None,
    }
}

#[cfg(windows)]
fn running_names(wanted: &BTreeSet<&str>) -> Option<BTreeSet<String>> {
    if wanted.is_empty() {
        return None;
    }
    let mut found = BTreeSet::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snapshot, &mut entry);
        while ok != 0 {
            let end = entry
                .szExeFile
                .iter()
                .position(|c| *c == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
            for candidate in wanted {
                if candidate.eq_ignore_ascii_case(&name) {
                    found.insert((*candidate).to_owned());
                }
            }
            ok = Process32NextW(snapshot, &mut entry);
        }
        let complete = windows_sys::Win32::Foundation::GetLastError()
            == windows_sys::Win32::Foundation::ERROR_NO_MORE_FILES;
        CloseHandle(snapshot);
        complete.then_some(found)
    }
}

pub fn analyze(matches: &[&Value], probe: &Value) -> Value {
    let names = matches.iter().filter_map(|row| executable(row)).collect();
    let running = running_names(&names);
    classify(matches, probe, running.as_ref())
}

fn classify(matches: &[&Value], probe: &Value, running: Option<&BTreeSet<String>>) -> Value {
    let busy = probe["state"] == "busy";
    let mut findings = Vec::new();
    for (index, row) in matches.iter().enumerate() {
        let process = executable(row);
        let seen = process.and_then(|name| running.map(|set| set.contains(name)));
        let kind = if row["scope"] != "global" {
            "local"
        } else if !busy {
            "configured"
        } else if seen == Some(true) {
            "running_global"
        } else if seen == Some(false) {
            "inactive_global"
        } else {
            "global"
        };
        findings.push(json!({"matchIndex":index,"kind":kind,"process":process,"running":seen}));
    }
    findings.sort_by_key(|item| match item["kind"].as_str() {
        Some("running_global") => 0,
        Some("global" | "configured") => 1,
        Some("inactive_global") => 2,
        _ => 3,
    });
    json!({"ownershipConfirmed":false,"findings":findings})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_hints_never_promote_local_or_available_bindings() {
        let local = json!({"source":"VS Code","scope":"local"});
        let global = json!({"source":"KeyScope","process":"PowerToys.exe","scope":"global"});
        let manual = json!({"source":"KeyScope","app":"PowerToys","scope":"global"});
        let names = BTreeSet::from(["PowerToys.exe".into(), "Code.exe".into()]);
        let busy = json!({"state":"busy"});
        let result = classify(&[&local, &manual, &global], &busy, Some(&names));
        assert_eq!(result["ownershipConfirmed"], false);
        assert_eq!(result["findings"][0]["matchIndex"], 2);
        assert_eq!(result["findings"][0]["kind"], "running_global");
        assert_eq!(result["findings"][1]["kind"], "global");
        assert_eq!(result["findings"][2]["kind"], "local");
        assert_eq!(
            classify(&[&global], &json!({"state":"available"}), Some(&names))["findings"][0]["kind"],
            "configured"
        );
        assert_eq!(
            classify(&[&global], &busy, None)["findings"][0]["running"],
            Value::Null
        );
        assert_eq!(
            classify(&[&global], &busy, Some(&BTreeSet::new()))["findings"][0]["kind"],
            "inactive_global"
        );
    }
}

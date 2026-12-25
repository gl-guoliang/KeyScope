use serde_json::Value;
#[cfg(windows)]
use serde_json::json;

const SPECIAL: &[(u32, &str)] = &[
    (8, "Backspace"),
    (9, "Tab"),
    (13, "Enter"),
    (19, "Pause"),
    (20, "CapsLock"),
    (27, "Esc"),
    (32, "Space"),
    (33, "PageUp"),
    (34, "PageDown"),
    (35, "End"),
    (36, "Home"),
    (37, "Left"),
    (38, "Up"),
    (39, "Right"),
    (40, "Down"),
    (44, "PrintScreen"),
    (45, "Insert"),
    (46, "Delete"),
    (106, "NumpadMultiply"),
    (107, "NumpadAdd"),
    (109, "NumpadSubtract"),
    (110, "NumpadDecimal"),
    (111, "NumpadDivide"),
    (144, "NumLock"),
    (145, "ScrollLock"),
    (186, ";"),
    (187, "="),
    (188, ","),
    (189, "-"),
    (190, "."),
    (191, "/"),
    (192, "Grave"),
    (219, "["),
    (220, "\\"),
    (221, "]"),
    (222, "'"),
];
#[cfg(windows)]
const MODS: [(&str, u32); 4] = [("Win", 8), ("Ctrl", 2), ("Alt", 1), ("Shift", 4)];
#[cfg(target_os = "macos")]
const MODS: [(&str, u32); 4] = [("Cmd", 8), ("Ctrl", 2), ("Option", 1), ("Shift", 4)];

fn name(v: u32) -> Option<String> {
    match v {
        48..=57 | 65..=90 => Some((v as u8 as char).to_string()),
        96..=105 => Some(format!("Numpad{}", v - 96)),
        112..=135 => Some(format!("F{}", v - 111)),
        _ => SPECIAL.iter().find(|x| x.0 == v).map(|x| x.1.to_string()),
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key(pub u32, pub u32);
impl Key {
    pub fn parse(s: &str) -> Result<Self, String> {
        let (mut m, mut v) = (0, 0);
        #[cfg(target_os = "macos")]
        let expanded = s
            .replace("⌘+", "⌘")
            .replace("⌃+", "⌃")
            .replace("⌥+", "⌥")
            .replace("⇧+", "⇧")
            .replace('⌘', "Cmd+")
            .replace('⌃', "Ctrl+")
            .replace('⌥', "Option+")
            .replace('⇧', "Shift+");
        #[cfg(target_os = "macos")]
        let s = expanded.as_str();
        for t in s.split('+') {
            let low = t.trim().to_ascii_lowercase();
            let part = match low.as_str() {
                "control" => "ctrl",
                #[cfg(windows)]
                "windows" | "meta" | "super" => "win",
                #[cfg(target_os = "macos")]
                "command" | "meta" | "super" => "cmd",
                #[cfg(target_os = "macos")]
                "alt" | "opt" => "option",
                "return" => "enter",
                "escape" => "esc",
                "del" => "delete",
                "ins" => "insert",
                "pgup" => "pageup",
                "pgdn" => "pagedown",
                "oem_plus" | "plus" | "equals" => "=",
                "minus" | "oem_minus" => "-",
                "backquote" | "`" => "grave",
                "prtsc" => "printscreen",
                "comma" => ",",
                "period" => ".",
                "slash" => "/",
                "backslash" => "\\",
                "semicolon" => ";",
                a => a,
            };
            if let Some(&(_, b)) = MODS.iter().find(|x| x.0.eq_ignore_ascii_case(part)) {
                if m & b != 0 {
                    return Err("修饰键重复".into());
                }
                m |= b;
            } else {
                if v != 0 {
                    return Err("仅支持一个主键，不支持连续组合键".into());
                }
                v = (8..=222)
                    .find(|&i| name(i).is_some_and(|x| x.eq_ignore_ascii_case(part)))
                    .ok_or_else(|| format!("不支持的键：{part}"))?;
            }
        }
        if v == 0 {
            return Err("请提供主键，例如 Ctrl+Shift+A".into());
        }
        Ok(Self(m, v))
    }
    pub fn label(self) -> Option<String> {
        let mut parts: Vec<_> = MODS
            .iter()
            .filter(|(_, b)| self.0 & b != 0)
            .map(|x| x.0)
            .collect();
        let last = name(self.1)?;
        parts.push(&last);
        Some(parts.join("+"))
    }
    pub fn probe(self) -> Value {
        #[cfg(target_os = "macos")]
        {
            crate::macos::probe(self)
        }
        #[cfg(windows)]
        {
            if self.1 == 123
                || matches!(
                    (self.0, self.1),
                    (3, 46) | (1, 9) | (2, 27) | (6, 27) | (8, 76)
                )
            {
                return json!({"state":"reserved"});
            }
            if self.0 == 0 && !matches!(self.1, 112..=135 | 44) {
                return json!({"state":"skipped"});
            }
            probe_win(self)
        }
    }
}

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterHotKey(hwnd: usize, id: i32, mods: u32, vk: u32) -> i32;
    fn UnregisterHotKey(hwnd: usize, id: i32) -> i32;
}
#[cfg(windows)]
fn probe_win(Key(m, v): Key) -> Value {
    // The registration belongs only to this thread. Release it immediately, before any allocation.
    unsafe {
        if RegisterHotKey(0, 503, m, v) != 0 {
            if UnregisterHotKey(0, 503) != 0 {
                return json!({"state":"available"});
            }
            return json!({"state":"error","code":std::io::Error::last_os_error().raw_os_error()});
        }
        let code = std::io::Error::last_os_error().raw_os_error();
        json!({"state":if code==Some(1409){"busy"}else{"error"},"code":code})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        for v in 8..223 {
            let k = Key(15, v);
            if let Some(s) = k.label() {
                assert_eq!(Key::parse(&s).unwrap(), k)
            }
        }
    }
    #[test]
    fn invalid() {
        for s in [
            "Ctrl+Ctrl+A",
            "Ctrl+",
            "A+B",
            "Win",
            "F25",
            "ctrl+k ctrl+t",
            "界",
            "Ctrl++",
        ] {
            assert!(Key::parse(s).is_err())
        }
    }
    #[test]
    fn normalize() {
        assert_eq!(
            Key::parse(" shift + CONTROL+a").unwrap().label().unwrap(),
            "Ctrl+Shift+A"
        );
        #[cfg(windows)]
        assert_eq!(Key::parse("F12").unwrap().probe()["state"], "reserved");
    }
    #[cfg(windows)]
    #[test]
    fn held_and_released() {
        // A second thread owns the key for the duration of this test.
        let key = (112..=135)
            .filter(|&k| k != 123)
            .map(|v| Key(7, v))
            .find(|k| k.probe()["state"] == "available")
            .unwrap();
        unsafe { assert_ne!(RegisterHotKey(0, 507, key.0, key.1), 0) }
        let state = std::thread::spawn(move || key.probe()).join().unwrap();
        unsafe { assert_ne!(UnregisterHotKey(0, 507), 0) }
        assert_eq!(state["state"], "busy");
        for _ in 0..3 {
            assert_eq!(key.probe()["state"], "available");
        }
    }
}

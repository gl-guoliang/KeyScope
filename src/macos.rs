use crate::key::Key;
use serde_json::{Value, json};
use std::{
    ffi::{CString, c_char},
    path::PathBuf,
};
unsafe extern "C" {
    fn ks_window(url: *const c_char) -> i32;
    fn ks_check(code: u32, mods: u32, status: *mut i32) -> i32;
    fn ks_system(keys: *mut u32, capacity: usize) -> i32;
    fn ks_running(name: *const c_char) -> bool;
}
pub fn support() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support"))
}
pub fn show(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let url = CString::new(url)?;
    match unsafe { ks_window(url.as_ptr()) } {
        0 => Ok(()),
        _ => Err("Unable to create KeyScope window".into()),
    }
}
pub fn handle() -> usize {
    1
}
pub fn running(name: &str) -> bool {
    CString::new(name).is_ok_and(|s| unsafe { ks_running(s.as_ptr()) })
}

// Internal key numbers shared with the web UI, translated to macOS ANSI positions.
fn position(v: u32) -> Option<u32> {
    Some(match v {
        65..=90 => [
            0, 11, 8, 2, 14, 3, 5, 4, 34, 38, 40, 37, 46, 45, 31, 35, 12, 15, 1, 17, 32, 9, 13, 7,
            16, 6,
        ][(v - 65) as usize],
        48..=57 => [29, 18, 19, 20, 21, 23, 22, 26, 28, 25][(v - 48) as usize],
        112..=131 => [
            122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80,
            90,
        ][(v - 112) as usize],
        96..=105 => [82, 83, 84, 85, 86, 87, 88, 89, 91, 92][(v - 96) as usize],
        8 => 51,
        9 => 48,
        13 => 36,
        27 => 53,
        32 => 49,
        33 => 116,
        34 => 121,
        35 => 119,
        36 => 115,
        37 => 123,
        38 => 126,
        39 => 124,
        40 => 125,
        46 => 117,
        106 => 67,
        107 => 69,
        109 => 78,
        110 => 65,
        111 => 75,
        186 => 41,
        187 => 24,
        188 => 43,
        189 => 27,
        190 => 47,
        191 => 44,
        192 => 50,
        219 => 33,
        220 => 42,
        221 => 30,
        222 => 39,
        _ => return None,
    })
}
pub fn symbolic() -> Option<Vec<Key>> {
    let mut raw = [0u32; 512];
    let count = unsafe { ks_system(raw.as_mut_ptr(), raw.len()) };
    let keys = raw.get(..usize::try_from(count).ok()?)?;
    Some(
        keys.iter()
            .filter_map(|entry| {
                let code = entry & 0xffff;
                let key = (8..=222).find(|&v| position(v) == Some(code))?;
                Some(Key(entry >> 16, key))
            })
            .collect(),
    )
}
pub fn probe(Key(mods, v): Key) -> Value {
    if mods == 0 && !(112..=131).contains(&v) {
        return json!({"state":"skipped"});
    }
    let Some(code) = position(v) else {
        return json!({"state":"unsupported"});
    };
    let mut status = 0;
    match unsafe { ks_check(code, mods, &mut status) } {
        0 => json!({"state":"available"}),
        1 => json!({"state":"busy","code":status}),
        _ => json!({"state":"error","code":status}),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mac_keys() {
        assert_eq!(Key::parse("⌘⇧A").unwrap(), Key(12, 65));
        assert_eq!(
            Key::parse("Command+Option+Ctrl+Space")
                .unwrap()
                .label()
                .unwrap(),
            "Cmd+Ctrl+Option+Space"
        );
        let keys = (48..=57)
            .chain(65..=90)
            .chain(112..=123)
            .map(|v| position(v).unwrap())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(keys.len(), 48);
        assert_eq!(position(65), Some(0));
        assert_eq!(position(32), Some(49));
    }
}
